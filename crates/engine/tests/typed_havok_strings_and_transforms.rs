//! Differential fixtures for Havok strings and transformss.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
type Recorded<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
mod hkstructurelayout_class_layout {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::strings_and_transforms::hkstructurelayout_class_layout;
    use engine_typed::havok::HAVOK;
    #[test]
    fn compute_member_size() {
        Diff::new(entry!(0x00dc_1690, hkstructurelayout_class_layout::compute_member_size(Ptr, Ptr, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let member = e.mem.alloc(32);
                e.mem.set_u8(member + 13, 0x14);
                let rules = e.mem.alloc(4);
                e.mem.set_u8(rules, 8);
                e.register_double(0x00d8_6940, |_, _| Ret {
                    eax: 3,
                    ..Ret::default()
                });

                args![member, rules, 0x13u32].to_vec()
            })
            .goes_by_address(&[0x00d8_6940, 0x00dc_1690]).run()
            .assert_same();
    }

    #[test]
    fn get_layout_alignment() {
        Diff::new(entry!(0x00dc_1850, hkstructurelayout_class_layout::get_layout_alignment(Ptr, u32, i32) -> i32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let member = e.mem.alloc(32);
                e.mem.set_u8(member + 13, 0x14);
                e.mem.set_u16(member + 14, 0x100);
                args![member, 0x13u32, 8i32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn retarget_class_inplace() {
        Diff::new(entry!(
            0x00dc_1960,
            hkstructurelayout_class_layout::retarget_class_inplace(Ptr, Ptr, Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let class = e.mem.alloc(96);
            let rules = e.mem.alloc(4);
            let map = e.mem.alloc(32);
            let router = e.mem.alloc(32);
            let data = e.mem.alloc(4);
            e.mem.set_u8(rules, 8);
            e.register_double(0x00c8_5750, move |_, _| router.into_ret());
            e.register_double(0x00d1_0710, move |e, args| {
                e.mem.set_u32(data, class);
                e.mem.set_u32(args[0], data);
                e.mem.set_u32(args[0] + 4, 1);
                Ret::default()
            });
            e.register_double(0x00cb_1870, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00d4_6d50, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00d4_6e20, |_, _| Ret {
                eax: 2,
                ..Ret::default()
            });
            e.register_double(0x00d4_6f70, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00d4_70d0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00d4_70e0, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![class, rules, map, 0u32].to_vec()
        })
        .goes_by_address(&[
            0x00c8_5750,
            0x00cb_1870,
            0x00d1_0710,
            0x00d4_6d50,
            0x00d4_6e20,
            0x00d4_6f70,
            0x00d4_70d0,
            0x00d4_70e0,
        ])
        .run()
        .assert_same();
    }
}
mod hkvector4_conversion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::strings_and_transforms::hkvector4_conversion;
    use engine_typed::havok::HAVOK;
    #[test]
    fn undoes_the_transform_of() {
        Diff::new(entry!(
            0x00c7_f840,
            hkvector4_conversion::undoes_the_transform_of(Ptr, Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let s = std::f32::consts::FRAC_1_SQRT_2;
            let translation: [f32; 4] = [1.0, 2.0, 3.0, 0.0];
            let quaternion: [f32; 4] = [0.0, 0.0, s, s];
            let scale: [f32; 4] = [2.0, 2.0, 2.0, 1.0];
            let vector: [f32; 4] = [1.0, 4.0, 3.0, 0.0];
            e.map(0x010c_7000, 0x1000);
            for lane in 0..4 {
                e.mem.set_f32(0x010c_71e0 + 4 * lane, -0.5);
            }
            let transform = e.mem.alloc(0x40);
            let vector_at = e.mem.alloc(0x10);
            let out = e.mem.alloc(0x10);
            for lane in 0..4usize {
                let at = 4 * lane as u32;
                e.mem.set_f32(transform + at, translation[lane]);
                e.mem.set_f32(transform + 0x10 + at, quaternion[lane]);
                e.mem.set_f32(transform + 0x20 + at, scale[lane]);
                e.mem.set_f32(vector_at + at, vector[lane]);
            }
            let (transform, vector, out) = (transform, vector_at, out);
            args![out, transform, vector].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkstringmap_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::strings_and_transforms::hkstringmap_dispatch;
    use engine_typed::havok::strings_and_transforms::HkCachedHashMap;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const GET_MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_SET: u32 = 0x00cb_1280;

    const STR_CMP: u32 = 0x00cb_0fa0;

    fn install(e: &mut Engine) -> Blocks {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
        e.mem.set_u32(vtable + 8, FREE_SLOT);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x24);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(GET_MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ALLOCATE_SLOT, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        let freed: Blocks = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&freed);
        e.register_double(FREE_SLOT, move |_, a| {
            seen.borrow_mut().push((a[1], a[2] as i32));
            Ret::default()
        });
        e.register(STR_CMP, |e, a| {
            let left = e.mem.cstr(a[0]);
            let right = e.mem.cstr(a[1]);
            Ret {
                eax: match left.cmp(&right) {
                    std::cmp::Ordering::Less => -1i32 as u32,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                },
                ..Ret::default()
            }
        });
        e.register(MEM_SET, |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[0] + i, a[1] as u8);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        freed
    }

    fn new_map(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x10);
        assert_eq!(e.call(0x00d8_7790, &args![this, 0u32]).u32(), this);
        this
    }

    const ALLOCATE_SLOT: u32 = 0x0900_0050;

    type Blocks = Rc<RefCell<Vec<(u32, i32)>>>;

    const FREE_SLOT: u32 = 0x0900_0051;

    #[test]
    fn hk_cached_hash_map_get_iterator() {
        Diff::new(entry!(
            0x00d8_7410,
            hkstringmap_dispatch::hk_cached_hash_map_get_iterator(Ptr<HkCachedHashMap>) -> i32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            install(e);
            let map = new_map(e);
            args![map].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_cached_hash_map_get_next() {
        Diff::new(entry!(
            0x00d8_7480,
            hkstringmap_dispatch::hk_cached_hash_map_get_next(Ptr<HkCachedHashMap>, i32) -> i32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let map = e.mem.alloc(0x10);
            e.mem.set_i32(map + 8, -1);
            assert_eq!(e.call(0x00d8_7410, &args![map]).i32(), 0);
            args![map, 5i32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkswepttransformutil_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::strings_and_transforms::hkswepttransformutil_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const EIGHTH_F64: u32 = 0x0109_24a8;

    const EPSILON_F32: u32 = 0x0104_da4c;

    const HALF_F32: u32 = 0x0101_6248;

    const HALF_F64: u32 = 0x0101_1588;

    type Lanes = [f32; 4];

    const ONES_F32X4: u32 = 0x010e_c7f0;

    const ONE_F64: u32 = 0x0101_2070;

    const ROTATION_SET: u32 = 0x00cb_2d90;

    const THREE_F32: u32 = 0x0101_7718;

    const THREE_HALVES_F64: u32 = 0x0101_6ff0;

    const THREE_QUARTERS_F64: u32 = 0x0101_de30;

    const XYZ_MASK: u32 = 0x010c_bfc0;

    const ZERO_F32: u32 = 0x0101_1d78;

    fn load_lanes(e: &Engine, address: u32) -> Lanes {
        std::array::from_fn(|lane| e.mem.f32(address + 4 * lane as u32))
    }

    fn store_lanes(e: &mut Engine, address: u32, value: Lanes) {
        for (lane, word) in value.iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, *word);
        }
    }

    const IDENTITY: [Lanes; 3] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
    ];

    fn install_rotation_set(e: &mut Engine, columns: [Lanes; 3]) -> Quaternions {
        let log: Quaternions = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&log);
        e.register_double(ROTATION_SET, move |e, a| {
            seen.borrow_mut().push(load_lanes(e, a[1]));
            for (index, column) in columns.iter().enumerate() {
                store_lanes(e, a[0] + 0x10 * index as u32, *column);
            }
            Ret::default()
        });
        log
    }

    fn motion_state(e: &mut Engine) -> u32 {
        record(
            e,
            0xa0,
            &[
                (0x40, [1.0, 2.0, 3.0, 1.0]),
                (0x50, [5.0, 6.0, 7.0, 0.5]),
                (0x60, [0.0, 0.0, 0.0, 1.0]),
                (0x70, [0.0, 0.6, 0.0, 0.8]),
                (0x80, [1.0, 1.0, 1.0, 0.0]),
                (0x90, [4.0, 8.0, 12.0, 16.0]),
            ],
        )
    }

    fn record(e: &mut Engine, size: u32, fields: &[(u32, Lanes)]) -> u32 {
        let at = e.mem.alloc(size);
        for (offset, lanes) in fields {
            store_lanes(e, at + offset, *lanes);
        }
        at
    }

    type Quaternions = Rc<RefCell<Vec<Lanes>>>;

    #[test]
    fn hk_swept_transform_util_warp_to() {
        Diff::new(entry!(
            0x00cf_1f80,
            hkswepttransformutil_dispatch::hk_swept_transform_util_warp_to(Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00cb_2d90])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(EIGHTH_F64, 0.125f64);
            e.set_global(THREE_QUARTERS_F64, 0.75f64);
            e.set_global(HALF_F64, 0.5f64);
            e.set_global(THREE_HALVES_F64, 1.5f64);
            e.set_global(ONE_F64, 1.0f64);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(EPSILON_F32, 1.192_092_9e-7f32);
            for lane in 0..4 {
                e.set_global(ONES_F32X4 + 4 * lane, 1.0f32);
                e.set_global(XYZ_MASK + 4 * lane, if lane < 3 { u32::MAX } else { 0 });
            }

            let _log = install_rotation_set(e, IDENTITY);
            let state = motion_state(e);

            e.mem.set_u32(state + 0x4c, 0x7f80_0001);
            let position = record(e, 0x10, &[(0, [10.0, 20.0, 30.0, 40.0])]);
            let rotation = record(e, 0x10, &[(0, [0.0, 0.0, 0.5, 0.5])]);
            args![position, rotation, state].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkthreadmemory_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::strings_and_transforms::hkthreadmemory_dispatch;
    use engine_typed::havok::HAVOK;
    #[test]
    fn the_tables_are_filled_from_the_sizes() {
        Diff::new(entry!(
            0x00d2_c100,
            hkthreadmemory_dispatch::the_tables_are_filled_from_the_sizes(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let object = e.mem.alloc(0x138);
            e.mem.write(object, &[0xcd; 0x138]);
            args![object].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkvector4_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::strings_and_transforms::hkvector4_dispatch;
    use engine_typed::havok::HAVOK;
    fn store(e: &mut Engine, addr: u32, v: Lanes) {
        for (lane, value) in v.iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, *value);
        }
    }

    type Lanes = [f32; 4];

    #[test]
    fn the_finite_check_stops_at_the_first_infinity_or_nan() {
        Diff::new(entry!(
            0x00c7_f4a0,
            hkvector4_dispatch::the_finite_check_stops_at_the_first_infinity_or_nan(Ptr, i32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let floats = e.mem.alloc(0x10);
            store(e, floats, [1.0, -2.0, 3.0, 4.0]);
            let out = e.mem.alloc(4);
            e.mem.set_u32(out, 0xcdcd_cdcd);
            args![out, 4i32, floats].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkstringptr_formatted_text {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_core::AbiFn;
    use engine_typed::havok::strings_and_transforms::hkstringptr_formatted_text::format_string;
    #[test]
    fn format_two_words_and_assign_twice() {
        Diff::new((0x00cb_0c70, format_string as AbiFn))
            .goes_by_address(&[0x00cb_0f50, 0x00cb_0c10, 0x00c8_5750])
            .setup(|e, _| {
                let receiver = e.mem.alloc(4);
                let format = e.mem.alloc(8);
                let router = e.mem.alloc(32);
                e.mem.set_u32(format, 0x6425_6425);
                e.register_double(0x00c8_5750, move |_, _| router.into_ret());
                e.register_double(0x00cb_0f50, |e, a| {
                    let first = e.mem.u8(a[3]);
                    let second = e.mem.u8(a[3] + 4);
                    e.mem.set_u8(a[0], b'0' + first);
                    e.mem.set_u8(a[0] + 1, b'0' + second);
                    e.mem.set_u8(a[0] + 2, 0);
                    2i32.into_ret()
                });
                e.register_double(0x00cb_0c10, |e, a| {
                    let previous = e.mem.u32(a[0]);
                    let pair = e.mem.u16(a[1]);
                    e.mem.set_u32(a[0], previous << 16 | u32::from(pair));
                    a[0].into_ret()
                });
                vec![receiver, format, 3, 7]
            })
            .run()
            .assert_same();
    }
}
mod hktreebundleraycastutil_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::strings_and_transforms::hktreebundleraycastutil_group;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Lanes = [f32; 4];

    fn store(e: &mut Engine, addr: u32, v: Lanes) {
        for (lane, value) in v.iter().enumerate() {
            e.mem
                .set_u32(addr.wrapping_add(4 * lane as u32), value.to_bits());
        }
    }

    fn put_vec(e: &mut Engine, addr: u32, v: Lanes) {
        store(e, addr, v);
    }

    fn put_rays(e: &mut Engine) -> (u32, u32) {
        let starts = e.mem.alloc(0x40);
        let ends = e.mem.alloc(0x40);
        let rays = [
            ([0.0, 0.0, 0.0, 0.0], [10.0, 0.0, 0.0, 0.0]),
            ([0.0, 0.1, 0.0, 0.0], [10.0, 0.1, 0.0, 0.0]),
            ([0.0, 5.0, 0.0, 0.0], [0.0, 15.0, -10.0, 0.0]),
        ];
        for (index, (start, end)) in rays.iter().enumerate() {
            put_vec(e, starts + 16 * index as u32, *start);
            put_vec(e, ends + 16 * index as u32, *end);
        }
        (starts, ends)
    }

    type Log = Rc<RefCell<Vec<Vec<u32>>>>;

    fn memory_fixture(e: &mut Engine) -> (Log, Log) {
        e.map(ROUTER_OBJECT, 0x100);
        e.map(ALLOCATOR_OBJECT, 0x100);
        e.map(TEMP_STACK, 0x1_0000);
        e.mem.set_u32(ROUTER_OBJECT, TEMP_STACK);
        e.mem.set_u32(ROUTER_OBJECT + 0x10, ALLOCATOR_OBJECT);
        e.mem.set_u32(ALLOCATOR_OBJECT, ALLOCATOR_TABLE);
        let mut table = vec![0u32; 5];
        table[3] = ALLOC_DOUBLE;
        table[4] = FREE_DOUBLE;
        e.put_vtable(ALLOCATOR_TABLE, &table);
        e.register(0x00c8_5750, |_, _| Ret {
            eax: ROUTER_OBJECT,
            ..Ret::default()
        });
        let allocs: Log = Rc::new(RefCell::new(Vec::new()));
        let frees: Log = Rc::new(RefCell::new(Vec::new()));
        let log = allocs.clone();
        e.register_double(ALLOC_DOUBLE, move |e, words| {
            let size = e.mem.u32(words[1]);
            log.borrow_mut().push(vec![size]);
            Ret {
                eax: e.mem.alloc(size.max(4)),
                ..Ret::default()
            }
        });
        let log = frees.clone();
        e.register_double(FREE_DOUBLE, move |_, words| {
            log.borrow_mut().push(vec![words[1], words[2]]);
            Ret::default()
        });
        (allocs, frees)
    }

    const ALLOCATOR_OBJECT: u32 = 0x0070_1000;

    const ALLOCATOR_TABLE: u32 = 0x0070_2000;

    const ALLOC_DOUBLE: u32 = 0x0070_3000;

    const FREE_DOUBLE: u32 = 0x0070_3010;

    const ROUTER_OBJECT: u32 = 0x0070_0000;

    const TEMP_STACK: u32 = 0x0072_0000;

    fn group_doubles(e: &mut Engine) -> Log {
        let cosines: Log = Rc::new(RefCell::new(Vec::new()));
        let log = cosines.clone();
        e.register_double(0x00ec_9f70, move |_, a| {
            log.borrow_mut().push(a.to_vec());
            Ret {
                st0: -0.9,
                ..Ret::default()
            }
        });
        e.register(0x00ec_9b00, |_, _| Ret {
            st0: 1.0,
            ..Ret::default()
        });
        e.map(0x0101_1590, 8);
        e.mem.set_f64(0x0101_1590, 0.5);
        cosines
    }

    fn group_outputs(e: &mut Engine) -> [u32; 5] {
        [
            0x5000_0000,
            e.mem.alloc(0x80),
            e.mem.alloc(8),
            e.mem.alloc(0x300),
            e.mem.alloc(8),
        ]
    }

    fn job_fixture(e: &mut Engine) -> JobFixture {
        e.map(MONITOR_STREAM, 0x100);
        e.map(0x0126_835c, 4);
        e.mem.set_u32(0x0126_835c, TLS_INDEX);
        e.register(0x00fd_f044, |_, _| Ret {
            eax: MONITOR_STREAM,
            ..Ret::default()
        });
        e.mem.set_u32(MONITOR_STREAM + 4, MONITOR_STREAM + 0x20);
        e.mem.set_u32(MONITOR_STREAM + 0xc, MONITOR_STREAM + 0x20);
        let jobs: Log = Rc::new(RefCell::new(Vec::new()));
        let events: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
        let log = jobs.clone();
        let order = events.clone();
        e.register_double(0x00d0_4b90, move |e, a| {
            let words: Vec<u32> = (0..0x1c).map(|i| e.mem.u32(a[1] + 4 * i)).collect();
            assert_eq!(a[2], 1);
            order.borrow_mut().push("job".to_string());
            log.borrow_mut().push([vec![a[0]], words].concat());
            Ret::default()
        });
        let order = events.clone();
        e.register_double(0x00d0_4380, move |_, a| {
            order.borrow_mut().push(format!("acquire {:x}", a[0]));
            Ret::default()
        });
        let runner = e.mem.alloc(8);
        e.mem.set_u32(runner, 0x0073_0000);
        e.put_vtable(0x0073_0000, &[0, 0, 0, 0x0073_1000, 0x0073_1010]);
        let order = events.clone();
        e.register_double(0x0073_1000, move |_, a| {
            order
                .borrow_mut()
                .push(format!("run {:x} {:x}", a[1], a[2]));
            Ret::default()
        });
        let order = events.clone();
        e.register_double(0x0073_1010, move |_, _| {
            order.borrow_mut().push("wait".to_string());
            Ret::default()
        });
        let params = e.mem.alloc(0x50);
        for word in 0..0x14u32 {
            e.mem.set_u32(params + 4 * word, 0x1000 + word);
        }
        e.mem.set_u32(params + 0x10, 0x5e5a);
        e.mem.set_u32(params + 0x24, 0x0100_0000);
        e.mem.set_u32(params + 0x2c, 0x0200_0000);
        JobFixture {
            jobs,
            events,
            params,
            runner,
        }
    }

    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct JobFixture {
        jobs: Log,
        events: Rc<RefCell<Vec<String>>>,
        params: u32,
        runner: u32,
    }

    const MONITOR_STREAM: u32 = 0x0070_4000;

    const TLS_INDEX: u32 = 7;

    #[test]
    fn the_bundle_writer_makes_single_and_group_records() {
        Diff::new(entry!(
            0x00e2_9a10,
            hktreebundleraycastutil_group::the_bundle_writer_makes_single_and_group_records(
                Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (starts, ends) = put_rays(e);

            let bundles = e.mem.alloc(0x40);
            e.mem.set_u32(bundles, 2);
            e.mem.set_u32(bundles + 0x10, 1);
            e.mem.set_u32(bundles + 0x14, 0);
            e.mem.set_u32(bundles + 0x18, 1);
            e.mem.set_u32(bundles + 0x24, 2);
            e.mem.set_u32(bundles + 0x28, 0);
            e.mem.set_u32(bundles + 0x2c, 0);
            e.mem.set_u32(bundles + 0x30, 0);
            e.mem.set_u32(bundles + 0x34, 0);
            let header = e.mem.alloc(0x10);
            e.mem.set_u32(header, bundles);
            e.mem.set_u32(header + 4, 3);
            let records = 0x5000_0000u32;
            let singles = e.mem.alloc(0x80);
            let groups = e.mem.alloc(0x300);
            e.mem.write(groups, &[0xee; 0x300]);
            let counts = e.mem.alloc(8);
            args![
                header,
                starts,
                ends,
                records,
                singles,
                counts,
                groups,
                counts + 4
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_tree_bundle_ray_cast_util_split_to_octant() {
        Diff::new(entry!(
            0x00e2_9b80,
            hktreebundleraycastutil_group::hk_tree_bundle_ray_cast_util_split_to_octant(
                Ptr, Ptr, i32, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0, 0x00ec_9b00])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (_, _) = memory_fixture(e);
            e.map(0x0101_1590, 8);
            e.mem.set_f64(0x0101_1590, 0.5);
            e.register(0x00ec_9b00, |_, a| {
                let base = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                let exponent = f64::from_bits(u64::from(a[2]) | u64::from(a[3]) << 32);
                Ret {
                    st0: base * 10.0 + exponent,
                    ..Ret::default()
                }
            });
            let reserves: Log = Rc::new(RefCell::new(Vec::new()));
            let log = reserves.clone();
            e.register_double(0x00c9_08c0, move |e, a| {
                log.borrow_mut().push(a.to_vec());
                let data = e.mem.alloc(4 * a[2].max(1));
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            let starts = e.mem.alloc(0x30);
            let ends = e.mem.alloc(0x30);
            let gaps = [
                [3.0f32, 4.0, 0.0, 1.0],
                [-3.0, 4.0, 0.0, 0.0],
                [3.0, -4.0, -12.0, 0.0],
            ];
            for (index, gap) in gaps.iter().enumerate() {
                put_vec(e, starts + 16 * index as u32, [1.0, 1.0, 1.0, 1.0]);
                let end: Lanes = std::array::from_fn(|lane| 1.0 + gap[lane]);
                put_vec(e, ends + 16 * index as u32, end);
            }
            let directions = e.mem.alloc(0x30);
            let lengths = e.mem.alloc(0x30);
            let octants = e.mem.alloc(96);
            for octant in 0..8u32 {
                e.mem.set_u32(octants + 12 * octant + 8, 0);
            }

            let roomy = e.mem.alloc(20);
            e.mem.set_u32(octants + 12, roomy);
            e.mem.set_u32(octants + 12 + 8, 5);
            let tight = e.mem.alloc(8);
            e.mem.set_u32(octants + 24, tight);
            e.mem.set_u32(octants + 24 + 8, 0x4000_0002);
            let counts = e.mem.alloc(0x20);
            e.mem.write(counts, &[0x77; 0x20]);
            args![starts, ends, 3i32, directions, lengths, octants, counts].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_indexed_builder_bundles_alike_rays() {
        Diff::new(entry!(
            0x00e2_9cd0,
            hktreebundleraycastutil_group::the_indexed_builder_bundles_alike_rays(
                Ptr, i32, Ptr, Ptr, u32, f32, f32, u32, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00e2_9920,
            0x00e2_9a10,
            0x00ec_9b00,
            0x00ec_9f70,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (_, _frees) = memory_fixture(e);
            let _cosines = group_doubles(e);
            let (starts, ends) = put_rays(e);
            let indices = e.mem.alloc(16);
            for (slot, ray) in [0u32, 1, 2].iter().enumerate() {
                e.mem.set_u32(indices + 4 * slot as u32, *ray);
            }
            let out = group_outputs(e);
            args![
                indices, 3i32, starts, ends, 0u32, 0.25f32, 2.0f32, out[0], out[1], out[2], out[3],
                out[4]
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_octant_builder_takes_only_the_rays_of_its_octant() {
        Diff::new(entry!(
            0x00e2_a010,
            hktreebundleraycastutil_group::the_octant_builder_takes_only_the_rays_of_its_octant(
                i32, Ptr, Ptr, i32, f32, f32, u32, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00e2_9920,
            0x00e2_9a10,
            0x00ec_9b00,
            0x00ec_9f70,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            memory_fixture(e);
            group_doubles(e);
            let (starts, ends) = put_rays(e);

            let out = group_outputs(e);
            args![0i32, starts, ends, 3i32, 0.25f32, 2.0f32, out[0], out[1], out[2], out[3], out[4]]
                .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_tree_bundle_ray_cast_util_start_world_ray_cast_with_auto_bundle_jobs() {
        Diff::new(entry!(0x00e2_a390, hktreebundleraycastutil_group::hk_tree_bundle_ray_cast_util_start_world_ray_cast_with_auto_bundle_jobs(u32, u32, u32, f32, f32, Ptr, u32, Ptr, u32, bool))).goes_by_address(&[0x00d0_4b90,0x00d0_4380]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let fixture = job_fixture(e);
args![0x10u32,
                0x20u32,
                3u32,
                1.5f32,
                2.5f32,
                fixture.params,
                0x77u32,
                fixture.runner,
                0x99u32,
                true].to_vec()
}).run().assert_same();
    }
}
mod hkswepttransformutil_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::strings_and_transforms::hkswepttransformutil_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    const EIGHTH_F64: u32 = 0x0109_24a8;

    const EPSILON_F32: u32 = 0x0104_da4c;

    const HALF_F32: u32 = 0x0101_6248;

    const HALF_F64: u32 = 0x0101_1588;

    type Lanes = [f32; 4];

    const ONES_F32X4: u32 = 0x010e_c7f0;

    const ONE_F64: u32 = 0x0101_2070;

    const ROTATION_SET: u32 = 0x00cb_2d90;

    const THREE_F32: u32 = 0x0101_7718;

    const THREE_HALVES_F64: u32 = 0x0101_6ff0;

    const THREE_QUARTERS_F64: u32 = 0x0101_de30;

    const XYZ_MASK: u32 = 0x010c_bfc0;

    const ZERO_F32: u32 = 0x0101_1d78;

    fn load_lanes(e: &Engine, address: u32) -> Lanes {
        std::array::from_fn(|lane| e.mem.f32(address + 4 * lane as u32))
    }

    fn store_lanes(e: &mut Engine, address: u32, value: Lanes) {
        for (lane, word) in value.iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, *word);
        }
    }

    const IDENTITY: [Lanes; 3] = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
    ];

    fn install_rotation_set(e: &mut Engine, columns: [Lanes; 3]) -> Quaternions {
        let log: Quaternions = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&log);
        e.register_double(ROTATION_SET, move |e, a| {
            seen.borrow_mut().push(load_lanes(e, a[1]));
            for (index, column) in columns.iter().enumerate() {
                store_lanes(e, a[0] + 0x10 * index as u32, *column);
            }
            Ret::default()
        });
        log
    }

    fn swept(e: &mut Engine, start: f32, inverse_step: f32) -> u32 {
        record(
            e,
            0x50,
            &[
                (0x00, [1.0, 2.0, 3.0, start]),
                (0x10, [5.0, 6.0, 7.0, inverse_step]),
                (0x20, [0.0, 0.0, 0.0, 1.0]),
                (0x30, [0.0, 0.6, 0.0, 0.8]),
                (0x40, [0.5, 0.25, 1.0, 0.0]),
            ],
        )
    }

    type Quaternions = Rc<RefCell<Vec<Lanes>>>;

    fn record(e: &mut Engine, size: u32, fields: &[(u32, Lanes)]) -> u32 {
        let at = e.mem.alloc(size);
        for (offset, lanes) in fields {
            store_lanes(e, at + offset, *lanes);
        }
        at
    }

    fn motion_state(e: &mut Engine) -> u32 {
        record(
            e,
            0xa0,
            &[
                (0x40, [1.0, 2.0, 3.0, 1.0]),
                (0x50, [5.0, 6.0, 7.0, 0.5]),
                (0x60, [0.0, 0.0, 0.0, 1.0]),
                (0x70, [0.0, 0.6, 0.0, 0.8]),
                (0x80, [1.0, 1.0, 1.0, 0.0]),
                (0x90, [4.0, 8.0, 12.0, 16.0]),
            ],
        )
    }

    #[test]
    fn hk_swept_transform_util_lerp2() {
        Diff::new(entry!(
            0x00cf_1510,
            hkswepttransformutil_link::hk_swept_transform_util_lerp2(Ptr, f32, Ptr)
        ))
        .goes_by_address(&[0x00cb_2d90])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(EIGHTH_F64, 0.125f64);
            e.set_global(THREE_QUARTERS_F64, 0.75f64);
            e.set_global(HALF_F64, 0.5f64);
            e.set_global(THREE_HALVES_F64, 1.5f64);
            e.set_global(ONE_F64, 1.0f64);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(EPSILON_F32, 1.192_092_9e-7f32);
            for lane in 0..4 {
                e.set_global(ONES_F32X4 + 4 * lane, 1.0f32);
                e.set_global(XYZ_MASK + 4 * lane, if lane < 3 { u32::MAX } else { 0 });
            }

            let _log = install_rotation_set(e, IDENTITY);
            let this = swept(e, 1.0, 0.5);
            let out = e.mem.alloc(0x40);
            args![this, 1.5f32, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_swept_transform_util_back_step_motion_state() {
        Diff::new(entry!(
            0x00cf_1b10,
            hkswepttransformutil_link::hk_swept_transform_util_back_step_motion_state(f32, Ptr)
        ))
        .goes_by_address(&[0x00cb_2d90])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(EIGHTH_F64, 0.125f64);
            e.set_global(THREE_QUARTERS_F64, 0.75f64);
            e.set_global(HALF_F64, 0.5f64);
            e.set_global(THREE_HALVES_F64, 1.5f64);
            e.set_global(ONE_F64, 1.0f64);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(EPSILON_F32, 1.192_092_9e-7f32);
            for lane in 0..4 {
                e.set_global(ONES_F32X4 + 4 * lane, 1.0f32);
                e.set_global(XYZ_MASK + 4 * lane, if lane < 3 { u32::MAX } else { 0 });
            }

            let _log = install_rotation_set(e, IDENTITY);
            let state = motion_state(e);
            args![1.5f32, state].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkunionfind_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::strings_and_transforms::hkunionfind_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    #[test]
    fn hk_union_find_reindex() {
        Diff::new(entry!(
            0x00d2_82c0,
            hkunionfind_link::hk_union_find_reindex(Ptr, Ptr, u32, Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log: crate::Recorded<(&'static str, Vec<u32>)> = Rc::new(RefCell::new(Vec::new()));
            let heap = e.mem.alloc(0x20);
            let sink = Rc::clone(&log);
            e.register_double(0x0900_0003, move |e, a| {
                sink.borrow_mut().push(("alloc", vec![e.mem.u32(a[1])]));
                Ret {
                    eax: e.mem.alloc(64),
                    ..Ret::default()
                }
            });
            let sink = Rc::clone(&log);
            e.register_double(0x0900_0004, move |_, a| {
                sink.borrow_mut().push(("free", vec![a[2]]));
                Ret::default()
            });
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0xc, 0x0900_0003);
            e.mem.set_u32(vtable + 0x10, 0x0900_0004);
            let chunk = e.mem.alloc(8);
            e.mem.set_u32(chunk, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0xc, chunk);
            e.mem.set_u32(router + 0x10, heap);
            e.register_double(0x00c8_5750, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(0x00c9_08c0, move |e, a| {
                sink.borrow_mut().push(("reserve", vec![a[2], a[3]]));
                let data = e.mem.alloc(64);
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });

            let data = e.mem.alloc(16);
            for (i, v) in [1u32, 0, 2].into_iter().enumerate() {
                e.mem.set_u32(data + 4 * i as u32, v);
            }
            let block = e.mem.alloc(8);
            e.mem.set_u32(block, data);
            let this = e.mem.alloc(8);
            e.mem.set_u32(this, block);
            e.mem.set_u32(this + 4, 3);
            let map_data = e.mem.alloc(16);
            for (i, v) in [0u32, 1, 1].into_iter().enumerate() {
                e.mem.set_u32(map_data + 4 * i as u32, v);
            }
            let map = e.mem.alloc(4);
            e.mem.set_u32(map, map_data);

            let out_data = e.mem.alloc(16);
            e.mem.set_u32(out_data, 10);
            e.mem.set_u32(out_data + 4, 20);
            let output = e.mem.alloc(12);
            e.mem.set_u32(output, out_data);
            e.mem.set_u32(output + 4, 2);
            args![this, map, 2u32, output].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkswepttransformutil_manifold {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::strings_and_transforms::hkswepttransformutil_manifold;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hk_swept_transform_util_lerp2_ha() {
        Diff::new(entry!(
            0x00cf_1710,
            hkswepttransformutil_manifold::hk_swept_transform_util_lerp2_ha(Ptr, f32, f32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            for i in 0..4 {
                e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
                e.mem.set_f32(0x010e_c7f0 + 4 * i, 1.0);
            }
            e.mem.set_f32(0x0101_6248, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f64(0x0109_24a8, 0.125);
            e.mem.set_f64(0x0101_de30, 0.75);
            e.mem.set_f64(0x0101_1588, 0.5);
            e.mem.set_f64(0x0101_6ff0, 1.5);
            let swept = e.mem.alloc(0x60);
            let out = e.mem.alloc(0x40);
            e.mem.set_f32(swept + 0x1c, 1.0);
            e.mem.set_f32(swept + 0x10, 8.0);
            e.mem.set_f32(swept + 0x2c, 1.0);
            e.mem.set_f32(swept + 0x3c, 1.0);
            args![swept, 0.625f32, 0.125f32, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn interpolate_by_fraction() {
        Diff::new(entry!(
            0x00cf_1920,
            hkswepttransformutil_manifold::interpolate_by_fraction(Ptr, f32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            for i in 0..4 {
                e.mem.set_u32(0x010c_44d0 + 4 * i, 0x8000_0000);
                e.mem.set_f32(0x010e_c7f0 + 4 * i, 1.0);
            }
            e.mem.set_f32(0x0101_6248, 0.5);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f64(0x0109_24a8, 0.125);
            e.mem.set_f64(0x0101_de30, 0.75);
            e.mem.set_f64(0x0101_1588, 0.5);
            e.mem.set_f64(0x0101_6ff0, 1.5);
            let swept = e.mem.alloc(0x60);
            let out = e.mem.alloc(0x40);
            e.mem.set_f32(swept + 0x1c, 1.0);
            e.mem.set_f32(swept + 0x10, 8.0);
            e.mem.set_f32(swept + 0x2c, 1.0);
            e.mem.set_f32(swept + 0x3c, 1.0);
            args![swept, 0.25f32, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkvector4_map_storage {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::strings_and_transforms::hkvector4_map_storage;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hk_vector4_is_normalized3() {
        Diff::new(entry!(0x00c7_f520, hkvector4_map_storage::hk_vector4_is_normalized3(Ptr, Ptr, f32) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                e.map(0x0101_2000, 0x1000);
                e.mem.set_f64(0x0101_2070, 1.0);
                let v = e.mem.alloc(16);
                let out = e.mem.alloc(4);
                for (i, x) in (0u32..).zip([0.6f32, 0.8, 0.0, 2.0]) {
                    e.mem.set_f32(v + i * 4, x);
                }
                args![v, out, 0.01f32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn check_unit_vector() {
        Diff::new(
            entry!(0x00c7_f5b0, hkvector4_map_storage::check_unit_vector(Ptr, Ptr, f32) -> Ptr),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0101_2000, 0x1000);
            e.mem.set_f64(0x0101_2070, 1.0);
            let v = e.mem.alloc(16);
            let out = e.mem.alloc(4);
            for (i, x) in (0u32..).zip([0.5f32, 0.5, 0.5, 0.5]) {
                e.mem.set_f32(v + i * 4, x);
            }
            args![v, out, 0.01f32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkswepttransformutil_motion_freeze {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::strings_and_transforms::hkswepttransformutil_motion_freeze;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hk_swept_transform_util_freeze_motion_state() {
        Diff::new(entry!(
            0x00cf_1d50,
            hkswepttransformutil_motion_freeze::hk_swept_transform_util_freeze_motion_state(
                f32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(0x0109_24a8, 0.0f64);
            e.set_global(0x0101_de30, 1.0f64);
            e.set_global(0x0101_1588, 0.5f64);
            e.set_global(0x0101_6ff0, 1.5f64);
            e.set_global(0x0101_2070, 1.0f64);
            e.set_global(0x0101_6248, 0.5f32);
            e.set_global(0x0101_1d78, 0.0f32);
            e.set_global(0x0101_7718, 3.0f32);
            for lane in 0..4u32 {
                e.set_global(0x010e_c7f0 + 4 * lane, 1.0f32);
            }
            let state = e.mem.alloc(0xb0);
            e.mem.set_f32(state + 0x40, 4.0);
            e.mem.set_f32(state + 0x50, 8.0);
            e.mem.set_f32(state + 0x4c, 1.0);
            e.mem.set_f32(state + 0x5c, 0.25);
            e.mem.set_f32(state + 0x6c, 1.0);
            e.mem.set_f32(state + 0x70, 1.0);
            args![2.0f32, state].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkstringmap_native_data {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::strings_and_transforms::hkstringmap_native_data;
    use engine_typed::havok::strings_and_transforms::HkCachedHashMap;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hk_cached_hash_map_insert() {
        Diff::new(entry!(
            0x00d8_74d0,
            hkstringmap_native_data::hk_cached_hash_map_insert(Ptr<HkCachedHashMap>, Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let table = e.mem.alloc(16);
            let data = e.mem.alloc(96);
            e.mem.set_u32(table, data);
            e.mem.set_u32(table + 4, 1);
            e.mem.set_u32(table + 8, 7);
            for i in 0..8 {
                e.mem.set_u32(data + i * 4, u32::MAX);
            }
            let key = e.mem.alloc(4);
            e.mem.set_u32(key, 65);
            e.mem.set_u32(data + 4, 65);
            e.mem.set_u32(data + 36, key);
            e.mem.set_u32(data + 68, 123);
            let other = e.mem.alloc(4);
            e.mem.set_u32(other, 73);
            args![table, other, 456u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn find_existing_string() {
        Diff::new(entry!(
            0x00d8_7580,
            hkstringmap_native_data::find_existing_string(Ptr<HkCachedHashMap>, Ptr) -> i32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let table = e.mem.alloc(16);
            let data = e.mem.alloc(96);
            e.mem.set_u32(table, data);
            e.mem.set_u32(table + 4, 1);
            e.mem.set_u32(table + 8, 7);
            for i in 0..8 {
                e.mem.set_u32(data + i * 4, u32::MAX);
            }
            let key = e.mem.alloc(4);
            e.mem.set_u32(key, 65);
            e.mem.set_u32(data + 4, 65);
            e.mem.set_u32(data + 36, key);
            e.mem.set_u32(data + 68, 123);
            e.register_double(0x00cb_0fa0, |_, a| Ret {
                eax: u32::from(a[0] != a[1]),
                ..Ret::default()
            });
            args![table, key].to_vec()
        })
        .goes_by_address(&[0x00cb_0fa0])
        .run()
        .assert_same();
    }

    #[test]
    fn erase_and_relocate() {
        Diff::new(entry!(
            0x00d8_76a0,
            hkstringmap_native_data::erase_and_relocate(Ptr<HkCachedHashMap>, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let table = e.mem.alloc(16);
            let data = e.mem.alloc(96);
            e.mem.set_u32(table, data);
            e.mem.set_u32(table + 4, 1);
            e.mem.set_u32(table + 8, 7);
            for i in 0..8 {
                e.mem.set_u32(data + i * 4, u32::MAX);
            }
            let key = e.mem.alloc(4);
            e.mem.set_u32(key, 65);
            e.mem.set_u32(data + 4, 65);
            e.mem.set_u32(data + 36, key);
            e.mem.set_u32(data + 68, 123);
            e.mem.set_u32(table + 4, 2);
            e.mem.set_u32(data + 8, 73);
            e.mem.set_u32(data + 40, 0x1234);
            e.mem.set_u32(data + 72, 456);
            args![table, 1u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn expand_string_table() {
        Diff::new(entry!(
            0x00d8_7860,
            hkstringmap_native_data::expand_string_table(Ptr<HkCachedHashMap>, i32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let table = e.mem.alloc(16);
            let data = e.mem.alloc(96);
            e.mem.set_u32(table, data);
            e.mem.set_u32(table + 4, 1);
            e.mem.set_u32(table + 8, 7);
            for i in 0..8 {
                e.mem.set_u32(data + i * 4, u32::MAX);
            }
            let key = e.mem.alloc(4);
            e.mem.set_u32(key, 65);
            e.mem.set_u32(data + 4, 65);
            e.mem.set_u32(data + 36, key);
            e.mem.set_u32(data + 68, 123);
            let vt = e.mem.alloc(12);
            e.mem.set_u32(vt + 4, 0x0900_0004);
            e.mem.set_u32(vt + 8, 0x0900_0008);
            let alloc = e.mem.alloc(4);
            e.mem.set_u32(alloc, vt);
            let router = e.mem.alloc(0x24);
            e.mem.set_u32(router + 16, alloc);
            e.register_double(0x00c8_5750, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(0x0900_0004, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register_double(0x0900_0008, |_, _| Ret::default());
            e.register_double(0x00cb_1280, |e, a| {
                for i in 0..a[2] {
                    e.mem.set_u8(a[0] + i, 0xff);
                }
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            args![table, 16u32].to_vec()
        })
        .goes_by_address(&[0x00c8_5750, 0x00cb_1280, 0x00d8_74d0])
        .run()
        .assert_same();
    }
}
mod hksystemclock_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::strings_and_transforms::hksystemclock_object;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CACHED_TICKS_PER_SECOND: u32 = 0x0126_9cc8;

    const FLOAT_TO_INT64: u32 = 0x00ec_62f6;

    const INITIAL_RATIO: u32 = 0x0106_b798;

    const QUERY_PERFORMANCE_COUNTER: u32 = 0x00fd_f0a0;

    const QUERY_PERFORMANCE_FREQUENCY: u32 = 0x00fd_f0a4;

    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    #[test]
    fn hk_windows_system_clock_get_ticks_per_second() {
        Diff::new(entry!(0x00dd_8e20, hksystemclock_object::hk_windows_system_clock_get_ticks_per_second(Ptr) -> u64))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let counters: Vec<u64> = vec![];
                let performance: Vec<u64> = vec![];
                let frequency: u64 = 5;

                e.map(0x0126_9000, 0x1000);
                e.map(0x0106_b000, 0x1000);
                e.mem.set_f64(INITIAL_RATIO, 1_000_000.0);
                let calls: Calls = Rc::new(RefCell::new(Vec::new()));
                let mut next_counter = 0;
                e.register_double(0x0b20_000c, move |_, _| {
                    let value = counters[next_counter];
                    next_counter += 1;
                    Ret {
                        eax: value as u32,
                        edx: (value >> 32) as u32,
                        ..Ret::default()
                    }
                });
                let mut next_performance = 0;
                e.register_double(QUERY_PERFORMANCE_COUNTER, move |e, a| {
                    e.mem.set_u64(a[0], performance[next_performance]);
                    next_performance += 1;
                    Ret::default()
                });
                let log = Rc::clone(&calls);
                e.register_double(QUERY_PERFORMANCE_FREQUENCY, move |e, a| {
                    log.borrow_mut()
                        .push((QUERY_PERFORMANCE_FREQUENCY, a.to_vec()));
                    e.mem.set_u64(a[0], frequency);
                    Ret {
                        eax: 1,
                        ..Ret::default()
                    }
                });
                e.register(FLOAT_TO_INT64, |_, a| {
                    let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                    let rate = value as i64;
                    Ret {
                        eax: rate as u32,
                        edx: (rate >> 32) as u32,
                        ..Ret::default()
                    }
                });
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 0xc, 0x0b20_000c);
                let clock = e.mem.alloc(0x10);
                e.mem.set_u32(clock, vtable);

                e.mem.set_u64(CACHED_TICKS_PER_SECOND, 123);
                args![clock].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkstringmap_record {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::strings_and_transforms::hkstringmap_record;
    use engine_typed::havok::strings_and_transforms::HkCachedHashMap;
    use std::cell::RefCell;
    use std::rc::Rc;
    const GET_MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_SET: u32 = 0x00cb_1280;

    const STR_CMP: u32 = 0x00cb_0fa0;

    fn insert(e: &mut Engine, map: u32, key: u32, value: u32) {
        e.call(0x00d8_74d0, &args![map, key, value]);
    }

    fn install(e: &mut Engine) -> Blocks {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
        e.mem.set_u32(vtable + 8, FREE_SLOT);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x24);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(GET_MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        e.register(ALLOCATE_SLOT, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        let freed: Blocks = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&freed);
        e.register_double(FREE_SLOT, move |_, a| {
            seen.borrow_mut().push((a[1], a[2] as i32));
            Ret::default()
        });
        e.register(STR_CMP, |e, a| {
            let left = e.mem.cstr(a[0]);
            let right = e.mem.cstr(a[1]);
            Ret {
                eax: match left.cmp(&right) {
                    std::cmp::Ordering::Less => -1i32 as u32,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                },
                ..Ret::default()
            }
        });
        e.register(MEM_SET, |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[0] + i, a[1] as u8);
            }
            Ret {
                eax: a[0],
                ..Ret::default()
            }
        });
        freed
    }

    fn new_map(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x10);
        assert_eq!(e.call(0x00d8_7790, &args![this, 0u32]).u32(), this);
        this
    }

    fn put_string(e: &mut Engine, text: &[u8]) -> u32 {
        let address = e.mem.alloc(text.len() as u32 + 4);
        e.mem.write(address, text);
        e.mem.set_u8(address + text.len() as u32, 0);
        address
    }

    const ALLOCATE_SLOT: u32 = 0x0900_0050;

    type Blocks = Rc<RefCell<Vec<(u32, i32)>>>;

    const FREE_SLOT: u32 = 0x0900_0051;

    #[test]
    fn hk_cached_hash_map_clear() {
        Diff::new(entry!(
            0x00d8_7760,
            hkstringmap_record::hk_cached_hash_map_clear(Ptr<HkCachedHashMap>)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            install(e);
            let map = new_map(e);
            for name in [b"x", b"y", b"z"] {
                let key = put_string(e, name);
                insert(e, map, key, 1);
            }
            args![map].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkversionreporter_scene {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::strings_and_transforms::hkversionreporter_scene;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARCHIVE_DESTRUCTOR: u32 = 0x00d6_0590;

    const ARRAY_ARCHIVE_CONSTRUCTOR: u32 = 0x00dd_a690;

    const COMPILER_STRING: u32 = 0x010d_15ac;

    const DISPLAY_STREAM_CONSTRUCTOR: u32 = 0x00dd_a6e0;

    const FORMAT_STRING: u32 = 0x010d_15a4;

    const GET_MEMORY_ROUTER: u32 = 0x00c8_5750;

    const PLATFORM_STRING: u32 = 0x010d_15b4;

    const STRING_BUF_CONSTRUCTOR: u32 = 0x00cb_bd80;

    const STRING_BUF_PRINTF: u32 = 0x00d6_1d00;

    const STR_LEN: u32 = 0x00cb_10d0;

    const VERSION_WORD_FIRST: u32 = 0x011b_5dc0;

    const VERSION_WORD_SECOND: u32 = 0x011b_5dbc;

    const WRITE16_UNSIGNED: u32 = 0x00d6_0920;

    const WRITE32: u32 = 0x00d6_0940;

    const WRITE_BYTE: u32 = 0x00d6_05d0;

    const WRITE_RAW: u32 = 0x00d6_07b0;

    type Bytes = Rc<RefCell<Vec<u8>>>;

    const FREE_HEAP_SLOT: u32 = 0x0900_00a1;

    const FREE_TEMPORARY_SLOT: u32 = 0x0900_00a0;

    type Frees = crate::Observations<(u32, u32, u32)>;

    #[allow(dead_code)] // Fixtures retain the handles and observations created by the original setup.
    struct Rig {
        sink: Bytes,
        frees: Frees,

        destroyed: Rc<RefCell<Vec<u32>>>,

        display_writer: Rc<Cell<u32>>,
    }

    #[test]
    fn hk_version_reporter_send_version_information() {
        Diff::new(entry!(0x00d6_1290, hkversionreporter_scene::hk_version_reporter_send_version_information(Ptr) -> u32)).goes_by_address(&[0x00d6_05d0, 0x00cb_10d0, 0x00d6_07b0, 0x00dd_a6e0, 0x00d6_0590, 0x00c8_5750, 0x00dd_a690, 0x00d6_0940, 0x00d6_0920]).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{



        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_cstr(PLATFORM_STRING, b"PC_32");
        e.mem.set_cstr(FORMAT_STRING, b"%s:%i");
        e.mem.set_cstr(COMPILER_STRING, b"MSVC");
        e.set_global(VERSION_WORD_FIRST, 0x1122_3344u32);
        e.set_global(VERSION_WORD_SECOND, 0x5566_7788u32);
        e.register(STR_LEN, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });


        let frees: Frees = Rc::new(RefCell::new(Vec::new()));
        let mut allocators = [0u32; 2];
        for (index, slot) in [FREE_TEMPORARY_SLOT, FREE_HEAP_SLOT]
            .into_iter()
            .enumerate()
        {
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0x10, slot);
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, vtable);
            allocators[index] = object;
            let log = Rc::clone(&frees);
            e.register_double(slot, move |_, a| {
                log.borrow_mut().push((slot, a[1], a[2]));
                Ret::default()
            });
        }
        let router = e.mem.alloc(0x24);
        e.mem.set_u32(router + 0xc, allocators[0]);
        e.mem.set_u32(router + 0x10, allocators[1]);
        e.register_double(GET_MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });

        let report = Rc::new(Cell::new(0u32));
        let array = Rc::new(Cell::new(0u32));
        let (r, a) = (Rc::clone(&report), Rc::clone(&array));
        e.register_double(ARRAY_ARCHIVE_CONSTRUCTOR, move |e, args| {
            r.set(args[0]);
            a.set(args[1]);

            let block = e.mem.alloc(64);
            e.mem.set_u32(args[1], block);
            e.mem.set_u32(args[1] + 8, 64);
            Ret::default()
        });
        let display_writer = Rc::new(Cell::new(0u32));
        let dw = Rc::clone(&display_writer);
        e.register_double(DISPLAY_STREAM_CONSTRUCTOR, move |_, args| {
            dw.set(args[1]);
            Ret::default()
        });
        let sink: Bytes = Rc::new(RefCell::new(Vec::new()));

        let write = {
            let (report, array, sink) = (Rc::clone(&report), Rc::clone(&array), Rc::clone(&sink));
            move |e: &mut Engine, this: u32, bytes: &[u8]| {
                if this == report.get() {
                    let at = array.get();
                    let size = e.mem.u32(at + 4);
                    let data = e.mem.u32(at);
                    e.mem.write(data + size, bytes);
                    e.mem.set_u32(at + 4, size + bytes.len() as u32);
                } else {
                    sink.borrow_mut().extend_from_slice(bytes);
                }
            }
        };
        let w = write.clone();
        e.register_double(WRITE_BYTE, move |e, a| {
            w(e, a[0], &[a[1] as u8]);
            Ret::default()
        });
        let w = write.clone();
        e.register_double(WRITE32, move |e, a| {
            w(e, a[0], &a[1].to_le_bytes());
            Ret::default()
        });
        let w = write.clone();
        e.register_double(WRITE16_UNSIGNED, move |e, a| {
            w(e, a[0], &(a[1] as u16).to_le_bytes());
            Ret::default()
        });
        let w = write;
        e.register_double(WRITE_RAW, move |e, a| {
            let bytes = e.mem.bytes(a[1], a[2]);
            w(e, a[0], &bytes);
            Ret::default()
        });
        let destroyed = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&destroyed);
        e.register_double(ARCHIVE_DESTRUCTOR, move |_, a| {
            log.borrow_mut().push(a[0]);
            Ret::default()
        });


        e.register(STRING_BUF_CONSTRUCTOR, |e, a| {
            e.mem.set_u32(a[0], a[0] + 0xc);
            e.mem.set_u32(a[0] + 4, 1);
            e.mem.set_u32(a[0] + 8, 0x8000_0080);
            Ret::default()
        });
        e.register(STRING_BUF_PRINTF, |e, a| {
            let mut text = e.mem.cstr(a[2]);
            text.extend_from_slice(format!(":{}", a[3]).as_bytes());
            let data = e.mem.u32(a[0]);
            e.mem.write(data, &text);
            e.mem.set_u8(data + text.len() as u32, 0);
            e.mem.set_u32(a[0] + 4, text.len() as u32 + 1);
            Ret::default()
        });
        let _rig = Rig{sink,
            frees,
            destroyed,
            display_writer,
        };
        let writer = e.mem.alloc(0x10);
args![writer].to_vec()
}).goes_by_address(&[0x00cb_bd80]).run().assert_same();
    }
}
mod hkswepttransformutil_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::strings_and_transforms::hkswepttransformutil_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const EIGHTH_F64: u32 = 0x0109_24a8;

    const EPSILON_F32: u32 = 0x0104_da4c;

    const HALF_F32: u32 = 0x0101_6248;

    const HALF_F64: u32 = 0x0101_1588;

    type Lanes = [f32; 4];

    const ONES_F32X4: u32 = 0x010e_c7f0;

    const ONE_F64: u32 = 0x0101_2070;

    const SET_ROTATED_DIR: u32 = 0x00c7_f700;

    const THREE_F32: u32 = 0x0101_7718;

    const THREE_HALVES_F64: u32 = 0x0101_6ff0;

    const THREE_QUARTERS_F64: u32 = 0x0101_de30;

    const XYZ_MASK: u32 = 0x010c_bfc0;

    const ZERO_F32: u32 = 0x0101_1d78;

    fn load_lanes(e: &Engine, address: u32) -> Lanes {
        std::array::from_fn(|lane| e.mem.f32(address + 4 * lane as u32))
    }

    fn store_lanes(e: &mut Engine, address: u32, value: Lanes) {
        for (lane, word) in value.iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, *word);
        }
    }

    const QUATERNION_SET: u32 = 0x00cb_26e0;

    fn motion_state(e: &mut Engine) -> u32 {
        record(
            e,
            0xa0,
            &[
                (0x40, [1.0, 2.0, 3.0, 1.0]),
                (0x50, [5.0, 6.0, 7.0, 0.5]),
                (0x60, [0.0, 0.0, 0.0, 1.0]),
                (0x70, [0.0, 0.6, 0.0, 0.8]),
                (0x80, [1.0, 1.0, 1.0, 0.0]),
                (0x90, [4.0, 8.0, 12.0, 16.0]),
            ],
        )
    }

    fn record(e: &mut Engine, size: u32, fields: &[(u32, Lanes)]) -> u32 {
        let at = e.mem.alloc(size);
        for (offset, lanes) in fields {
            store_lanes(e, at + offset, *lanes);
        }
        at
    }

    #[test]
    fn hk_swept_transform_util_set_centre_of_rotation_local() {
        Diff::new(entry!(
            0x00cf_14a0,
            hkswepttransformutil_sdk::hk_swept_transform_util_set_centre_of_rotation_local(
                Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00c7_f700])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(EIGHTH_F64, 0.125f64);
            e.set_global(THREE_QUARTERS_F64, 0.75f64);
            e.set_global(HALF_F64, 0.5f64);
            e.set_global(THREE_HALVES_F64, 1.5f64);
            e.set_global(ONE_F64, 1.0f64);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(EPSILON_F32, 1.192_092_9e-7f32);
            for lane in 0..4 {
                e.set_global(ONES_F32X4 + 4 * lane, 1.0f32);
                e.set_global(XYZ_MASK + 4 * lane, if lane < 3 { u32::MAX } else { 0 });
            }

            let seen: Rc<RefCell<Vec<(u32, Lanes)>>> = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&seen);
            e.register_double(SET_ROTATED_DIR, move |e, a| {
                let v = load_lanes(e, a[2]);
                log.borrow_mut().push((a[1], v));
                store_lanes(e, a[0], v.map(|x| x * 2.0));
                Ret::default()
            });
            let state = motion_state(e);
            let centre = record(e, 0x10, &[(0, [3.0, 5.0, 7.0, 9.0])]);
            args![centre, state].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_swept_transform_util_warp_to_ov2() {
        Diff::new(entry!(
            0x00cf_2020,
            hkswepttransformutil_sdk::hk_swept_transform_util_warp_to_ov2(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00cb_26e0])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(EIGHTH_F64, 0.125f64);
            e.set_global(THREE_QUARTERS_F64, 0.75f64);
            e.set_global(HALF_F64, 0.5f64);
            e.set_global(THREE_HALVES_F64, 1.5f64);
            e.set_global(ONE_F64, 1.0f64);
            e.set_global(HALF_F32, 0.5f32);
            e.set_global(ZERO_F32, 0.0f32);
            e.set_global(THREE_F32, 3.0f32);
            e.set_global(EPSILON_F32, 1.192_092_9e-7f32);
            for lane in 0..4 {
                e.set_global(ONES_F32X4 + 4 * lane, 1.0f32);
                e.set_global(XYZ_MASK + 4 * lane, if lane < 3 { u32::MAX } else { 0 });
            }

            e.register_double(QUATERNION_SET, |e, a| {
                store_lanes(e, a[0], [0.5, 0.25, 0.125, 1.0]);
                Ret::default()
            });
            let state = motion_state(e);
            e.mem.set_u32(state + 0x4c, 0x7f80_0001);
            let transform = record(
                e,
                0x40,
                &[
                    (0x00, [0.0, 1.0, 0.0, 0.0]),
                    (0x10, [-1.0, 0.0, 0.0, 0.0]),
                    (0x20, [0.0, 0.0, 1.0, 0.0]),
                    (0x30, [100.0, 200.0, 300.0, 1.0]),
                ],
            );
            args![transform, state].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hksystemclock_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::strings_and_transforms::hksystemclock_sdk;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hk_windows_system_clock_get_tick_counter() {
        Diff::new(entry!(
            0x00dd_8e00,
            hksystemclock_sdk::hk_windows_system_clock_get_tick_counter(Ptr) -> u64
        ))
        .family(&HAVOK)
        .setup(|e, _| {
            e.start_repeatable_clock();
            vec![0]
        })
        .run()
        .assert_same();
    }
}
mod hktagfilereader_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::strings_and_transforms::hktagfilereader_sdk;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    type RecordedCalls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn stream(e: &mut Engine, data: &[u8]) -> (u32, RecordedCalls) {
        let log = Rc::new(RefCell::new(Vec::new()));
        for slot in [0x1cu32, 0x20] {
            let l = Rc::clone(&log);
            e.register_double(0x0b10_0000 + slot, move |_, a| {
                l.borrow_mut().push((slot, a[1..].to_vec()));
                Ret::default()
            });
        }
        let bytes = data.to_vec();
        e.register_double(0x0b10_0010, move |e, a| {
            let count = bytes.len().min(a[2] as usize);
            e.mem.write(a[1], &bytes[..count]);
            Ret {
                eax: count as u32,
                ..Ret::default()
            }
        });
        let vtable = e.mem.alloc(0x40);
        for slot in [0x10u32, 0x1c, 0x20] {
            e.mem.set_u32(vtable + slot, 0x0b10_0000 + slot);
        }
        let object = e.mem.alloc(0x10);
        e.mem.set_u32(object, vtable);
        (object, log)
    }

    #[test]
    fn hk_tagfile_reader_detect_format() {
        Diff::new(entry!(0x00dc_ca60, hktagfilereader_sdk::hk_tagfile_reader_detect_format(u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{

        let mut magic = vec![];
        magic.extend(0xcab0_0d1eu32.to_le_bytes());
        magic.extend(0xd011_faceu32.to_le_bytes());
        magic.extend([0u8; 8]);
        let (binary, _log) = stream(e, &magic);
        let out = e.mem.alloc(4);



        let _frame = e.next_stack_local(0x20);
args![out, binary].to_vec()
}).run().assert_same();
    }
}
mod hkthreadmemory_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::strings_and_transforms::hkthreadmemory_service;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hk_thread_memory_hk_thread_memory() {
        Diff::new(entry!(0x00d2_c720, hkthreadmemory_service::hk_thread_memory_hk_thread_memory(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let object = e.mem.alloc(0x138);
        e.mem.write(object, &[0xcd; 0x138]);
args![object].to_vec()
}).run().assert_same();
    }
}
mod hkthreadmemory_spatial {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::strings_and_transforms::hkthreadmemory_spatial;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const VTABLE: u32 = 0x010c_acd0;

    fn fixture(e: &mut Engine) -> (u32, u32, Calls) {
        e.map(BLOCKS, 0x1_0000);
        e.put_vtable(VTABLE, &[0, 0x00d2_c5a0, 0x00d2_c600]);
        let this = e.mem.alloc(THREAD_MEMORY_SIZE);
        let allocator = e.mem.alloc(8);
        let slots: Vec<u32> = (0..12).map(|slot| double_at(4 * slot)).collect();
        e.put_vtable(ALLOCATOR_TABLE, &slots);
        e.mem.set_u32(allocator, ALLOCATOR_TABLE);
        e.mem.set_u32(this, VTABLE);
        e.mem.set_u32(this + 4, allocator);
        e.call(0x00d2_c100, &args![this]);
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for slot in [4u32, 8, 0x18, 0x1c, 0x24, 0x28, 0x2c] {
            let calls = calls.clone();
            e.register_double(double_at(slot), move |e, words| {
                let mut recorded = words.to_vec();
                match slot {
                    0x18 => {
                        for index in 0..words[2].min(8) {
                            e.mem
                                .set_u32(words[1] + 4 * index, BLOCKS + 0x8000 + 0x100 * index);
                        }
                    }
                    0x1c => {
                        for index in 0..words[2].min(8) {
                            recorded.push(e.mem.u32(words[1] + 4 * index));
                        }
                    }
                    _ => {}
                }
                calls.borrow_mut().push((double_at(slot), recorded));
                let eax = match slot {
                    4 => NEW_BLOCK,
                    0x24 => 1,
                    0x2c => 0x77,
                    _ => 0,
                };
                Ret {
                    eax,
                    ..Ret::default()
                }
            });
        }
        (this, allocator, calls)
    }

    const ALLOCATOR_TABLE: u32 = 0x0060_0000;

    const BLOCKS: u32 = 0x0090_0000;

    type Calls = crate::Observations<(u32, Vec<u32>)>;

    const NEW_BLOCK: u32 = 0xa110;

    const THREAD_MEMORY_SIZE: u32 = 0x138;

    fn double_at(slot: u32) -> u32 {
        DOUBLES + slot
    }

    const DOUBLES: u32 = 0x0060_1000;

    fn put_list(e: &mut Engine, this: u32, class: u32, count: u32) {
        for n in 0..count {
            let next = if n + 1 < count {
                BLOCKS + 0x10 * (n + 1)
            } else {
                0
            };
            e.mem.set_u32(BLOCKS + 0x10 * n, next);
        }
        e.mem
            .set_u32(this + 0xc + 8 * class, if count > 0 { BLOCKS } else { 0 });
        e.mem.set_u32(this + 0x10 + 8 * class, count);
    }

    #[test]
    fn hk_thread_memory_block_alloc_batch() {
        Diff::new(entry!(
            0x00d2_c030,
            hkthreadmemory_spatial::hk_thread_memory_block_alloc_batch(Ptr, Ptr, i32, i32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (this, _allocator, _calls) = fixture(e);
            let out = e.mem.alloc(16);
            args![this, out, 3i32, 0x20i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_thread_memory_block_free_batch() {
        Diff::new(entry!(
            0x00d2_c090,
            hkthreadmemory_spatial::hk_thread_memory_block_free_batch(Ptr, Ptr, i32, i32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (this, _allocator, _calls) = fixture(e);
            let blocks = e.mem.alloc(8);
            e.mem.set_u32(blocks, BLOCKS + 0x40);
            e.mem.set_u32(blocks + 4, BLOCKS + 0x50);
            args![this, blocks, 2i32, 0x20i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_row_emptier_pops_blocks_and_stores_a_null_for_a_null_head() {
        Diff::new(entry!(
            0x00d2_c520,
            hkthreadmemory_spatial::the_row_emptier_pops_blocks_and_stores_a_null_for_a_null_head(
                Ptr, i32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let (this, _, _calls) = fixture(e);
            put_list(e, this, 2, 6);
            args![this, 2i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_thread_memory_get_allocated_size() {
        Diff::new(entry!(0x00d2_c680, hkthreadmemory_spatial::hk_thread_memory_get_allocated_size(Ptr, u32, i32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).float_sweep(24).setup(|e,_|{


        let (this, _allocator, _calls) = fixture(e);


args![this, 0x4321u32, 0x25i32].to_vec()
}).run().assert_same();
    }
}
mod hkthreadmemory_thread_cache {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::strings_and_transforms::hkthreadmemory_thread_cache;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hk_thread_memory_on_row_full() {
        Diff::new(entry!(
            0x00d2_c450,
            hkthreadmemory_thread_cache::hk_thread_memory_on_row_full(Ptr, i32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x140);
            let head = e.mem.alloc(32);
            let next = e.mem.alloc(32);
            e.mem.set_u32(head, next);
            e.mem.set_u32(next, 0);
            e.mem.set_u32(this + 8, 4);
            e.mem.set_u8(this + 0xda, 2);
            e.mem.set_u32(this + 0x1c, head);
            e.mem.set_u32(this + 0x20, 2);
            e.mem.set_u32(this + 0x9c, 32);
            e.mem.set_u32(this + 8, 2);
            let block = e.mem.alloc(32);
            let vt = e.mem.alloc(32);
            e.mem.set_u32(vt + 0x1c, 0x0900_001c);
            let allocator = e.mem.alloc(4);
            e.mem.set_u32(allocator, vt);
            e.mem.set_u32(this + 4, allocator);
            e.register_double(0x0900_001c, |_, _| Ret::default());
            args![this, 2i32, block].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_thread_memory_block_alloc() {
        Diff::new(entry!(0x00d2_c5a0, hkthreadmemory_thread_cache::hk_thread_memory_block_alloc(Ptr, i32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .setup(|e, _| {
                let this = e.mem.alloc(0x140);
                let head = e.mem.alloc(32);
                let next = e.mem.alloc(32);
                e.mem.set_u32(head, next);
                e.mem.set_u32(next, 0);
                e.mem.set_u32(this + 8, 4);
                e.mem.set_u8(this + 0xda, 2);
                e.mem.set_u32(this + 0x1c, head);
                e.mem.set_u32(this + 0x20, 2);
                e.mem.set_u32(this + 0x9c, 32);
                args![this, 32i32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_thread_memory_block_free() {
        Diff::new(entry!(
            0x00d2_c600,
            hkthreadmemory_thread_cache::hk_thread_memory_block_free(Ptr, u32, i32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x140);
            let head = e.mem.alloc(32);
            let next = e.mem.alloc(32);
            e.mem.set_u32(head, next);
            e.mem.set_u32(next, 0);
            e.mem.set_u32(this + 8, 4);
            e.mem.set_u8(this + 0xda, 2);
            e.mem.set_u32(this + 0x1c, head);
            e.mem.set_u32(this + 0x20, 2);
            e.mem.set_u32(this + 0x9c, 32);
            let block = e.mem.alloc(32);
            args![this, block, 32i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_thread_memory_release_cached_memory() {
        Diff::new(entry!(
            0x00d2_c7a0,
            hkthreadmemory_thread_cache::hk_thread_memory_release_cached_memory(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            let this = e.mem.alloc(0x140);
            let head = e.mem.alloc(32);
            let next = e.mem.alloc(32);
            e.mem.set_u32(head, next);
            e.mem.set_u32(next, 0);
            e.mem.set_u32(this + 8, 4);
            e.mem.set_u8(this + 0xda, 2);
            e.mem.set_u32(this + 0x1c, head);
            e.mem.set_u32(this + 0x20, 2);
            e.mem.set_u32(this + 0x9c, 32);
            e.register_double(0x00d2_c520, |e, a| {
                e.mem.set_u32(a[0] + 12 + 8 * a[1], 0);
                e.mem.set_u32(a[0] + 16 + 8 * a[1], 0);
                Ret::default()
            });
            args![this].to_vec()
        })
        .goes_by_address(&[0x00d2_c520])
        .run()
        .assert_same();
    }
}
mod hkswepttransform_vector {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::strings_and_transforms::hkswepttransform_vector;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ROTATION_SET: u32 = 0x00cb_2d90;

    const VECTOR_ONES: u32 = 0x010e_c7f0;

    fn rotation_double(e: &mut Engine) -> Rc<RefCell<Vec<Vec4>>> {
        let log = Rc::new(RefCell::new(Vec::new()));
        let seen = Rc::clone(&log);
        e.register_double(ROTATION_SET, move |e, a| {
            seen.borrow_mut().push(load_vec(e, a[1]));
            store_vec(e, a[0], [1.0, 0.0, 0.0, 0.0]);
            store_vec(e, a[0] + 0x10, [0.0, 1.0, 0.0, 0.0]);
            store_vec(e, a[0] + 0x20, [0.0, 0.0, 1.0, 0.0]);
            Ret::default()
        });
        log
    }

    fn swept(e: &mut Engine, rotations: [Vec4; 2], offset: Vec4) -> u32 {
        let this = e.mem.alloc(0x50);
        store_vec(e, this, [1.0, 2.0, 3.0, 2.0]);
        store_vec(e, this + 0x10, [5.0, 6.0, 7.0, 0.5]);
        store_vec(e, this + 0x20, rotations[0]);
        store_vec(e, this + 0x30, rotations[1]);
        store_vec(e, this + 0x40, offset);
        this
    }

    type Vec4 = [f32; 4];

    pub(crate) fn load_vec(e: &Engine, address: u32) -> Vec4 {
        std::array::from_fn(|lane| f32::from_bits(e.mem.u32(address + 4 * lane as u32)))
    }

    pub(crate) fn store_vec(e: &mut Engine, address: u32, value: Vec4) {
        for (lane, part) in value.into_iter().enumerate() {
            e.mem.set_u32(address + 4 * lane as u32, part.to_bits());
        }
    }

    #[test]
    fn hk_swept_transform_approx_transform_at() {
        Diff::new(entry!(
            0x00cf_22d0,
            hkswepttransform_vector::hk_swept_transform_approx_transform_at(Ptr, f32, Ptr)
        ))
        .goes_by_address(&[0x00cb_2d90])
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0020_0000);
            store_vec(e, VECTOR_ONES, [1.0; 4]);

            e.mem.set_f32(0x0101_1d78, 0.0);
            e.mem.set_f32(0x0101_7718, 3.0);
            e.mem.set_f32(0x0101_6248, 0.5);

            let _log = rotation_double(e);
            let identity = [0.0, 0.0, 0.0, 1.0];
            let this = swept(e, [identity, identity], [1.0, 0.0, 0.0, 0.0]);
            let out = e.mem.alloc(0x40);

            args![this, 4.0f32, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
