//! Differential fixtures for Havok animation and bounds.
use engine as _;
mod hkadetectragdollpenetration_animation_contacts {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_bounds::hkadetectragdollpenetration_animation_contacts;
    #[test]
    fn hka_detect_ragdoll_penetration_detect_penetration() {
        Diff::new(entry!(0x00d1_fb00, hkadetectragdollpenetration_animation_contacts::hka_detect_ragdoll_penetration_detect_penetration(Ptr, Ptr, Ptr, Ptr) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f32(0x0104_da48, 1.0e20);
                e.mem.set_f32(0x0104_e148, -1.0e20);
                let detector = e.mem.alloc(48);
                let found = e.mem.alloc(4);
                let pose = e.mem.alloc(48);
                let hits = e.mem.alloc(16);
                let skeleton = e.mem.alloc(32);
                let parents = e.mem.alloc(8);
                let states = e.mem.alloc(8);
                let flags = e.mem.alloc(8);
                let vectors = e.mem.alloc(96);
                let caster = e.mem.alloc(8);
                let table = e.mem.alloc(8);
                e.mem.set_u32(caster, table);
                e.mem.set_u32(table + 4, 0x0300_0014);
                e.mem.set_u32(detector + 12, caster);
                e.mem.set_u32(detector + 8, skeleton);
                e.mem.set_u32(skeleton + 12, parents);
                e.mem.set_u32(detector + 20, 2);
                e.mem.set_u32(detector + 24, states);
                e.mem.set_u32(detector + 28, 2);
                e.mem.set_u32(states, 1);
                e.mem.set_u32(pose + 16, vectors);
                e.mem.set_f32(vectors + 48, 5.0 + case.word(0) as f32);
                e.mem.set_u32(pose + 28, flags);
                e.mem.set_u32(hits + 4, 1);
                e.mem.set_u8(found, 1);
                e.register_double(0x00da_0b30, |e, a| {
                    e.mem.set_u8(a[1], 1);
                    a[1].into_ret()
                });
                let hit=0u8; e.register_double(0x0300_0014, move |e, a| {
                    e.mem.set_u8(a[1], hit);
                    Ret::default()
                });
                e.register_double(0x00cf_24a0, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![detector, found, pose, hits].to_vec()
            })
            .goes_by_address(&[0x00da_0b30,0x00cf_24a0]).run()
            .assert_same();
    }
}
mod hkafootstepanalysisinfo_animation_contacts {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_bounds::hkafootstepanalysisinfo_animation_contacts;
    #[test]
    fn append_footstep_analysis() {
        Diff::new(entry!(0x00e4_0ec0, hkafootstepanalysisinfo_animation_contacts::append_footstep_analysis(Ptr, u32, f32, f32, f32, u32, u32, u32, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let owner = e.mem.alloc(32);
                let data = e.mem.alloc(16);
                e.mem.set_u32(owner + 8, data);
                e.mem.set_u32(owner + 16, 4);
                let router = e.mem.alloc(32);
                let heap = e.mem.alloc(8);
                let table = e.mem.alloc(8);
                let block = e.mem.alloc(0x98);
                e.mem.set_u32(router + 16, heap);
                e.mem.set_u32(heap, table);
                e.mem.set_u32(table + 4, 0x0300_0014);
                e.register_double(0x00c8_5750, move |_, _| router.into_ret());
                e.register_double(0x0300_0014, move |_, _| block.into_ret());
                e.register_double(0x00e4_0800, |_, a| a[0].into_ret());
                e.register_double(0x00c9_0510, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });
                e.register_double(0x00c9_05b0, |_, _| Ret {
                    eax: 0,
                    ..Ret::default()
                });

                args![owner, 2u32, 0.5f32, 1.0f32, 2.0f32, 1u32, 2u32, 3u32, 4u32, 5u32+case.word(0)].to_vec()
            })
            .goes_by_address(&[0x00c8_5750,0x00e4_0800]).run()
            .assert_same();
    }
}
mod hkaabb_callback {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_bounds::hkaabb_callback;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hk_aabb_is_valid() {
        Diff::new(entry!(0x00da_0b30, hkaabb_callback::hk_aabb_is_valid(Ptr, Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let lower: [f32; 3] = [-1.0, -2.0, -3.0];
                let upper: [f32; 3] = [1.0, 2.0, 3.0];
                let this = e.mem.alloc(0x20);
                let result = e.mem.alloc(8);
                e.mem.set_u8(result, 0xee);
                for (lane, (low, high)) in lower.iter().zip(&upper).enumerate() {
                    e.mem.set_f32(this + 4 * lane as u32, *low);
                    e.mem.set_f32(this + 0x10 + 4 * lane as u32, *high);
                }
                e.mem.set_u32(this + 12, 0x7fc0_0000);
                e.mem.set_u32(this + 0x1c, 0x7f80_0000 + case.word(0));
                args![this, result].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkafootstepanalysisinfo_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_bounds::hkafootstepanalysisinfo_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const CAPACITY_MASK: u32 = 0x3fff_ffff;

    const INFO_SIZE: u32 = 0x98;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const STRING_COPY: u32 = 0x00cb_1090;

    const STRING_LENGTH: u32 = 0x00cb_10d0;

    const ALLOCATE_SIZED_SLOT: u32 = 0x0900_0022;

    const ALLOCATE_SLOT: u32 = 0x0900_0021;

    const FREE_ARRAY_SLOT: u32 = 0x0900_0023;

    type Log = Rc<RefCell<Vec<(u32, Words)>>>;

    const REPORTED_EXTRA: u32 = 4;

    fn regrow(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let old = e.mem.u32(array);
        let used = e.mem.u32(array + 4) * element;
        let fresh = e.mem.alloc(capacity * element);
        let kept = e.mem.bytes(old, used);
        e.mem.write(fresh, &kept);
        e.mem.set_u32(array, fresh);
        e.mem.set_u32(array + 8, capacity);
    }

    fn text(e: &mut Engine, text: &[u8]) -> u32 {
        let at = e.mem.alloc(text.len() as u32 + 1);
        e.mem.set_cstr(at, text);
        at
    }

    type Words = Vec<u32>;

    fn container(e: &mut Engine, capacity: u32) -> u32 {
        let this = e.mem.alloc(0x20);
        let data = e.mem.alloc(4 * capacity);
        e.mem.set_u32(this + 8, data);
        e.mem.set_u32(this + 0x10, capacity);
        this
    }

    #[test]
    fn hka_footstep_analysis_info() {
        Diff::new(entry!(0x00e4_0800, hkafootstepanalysisinfo_dispatch::hka_footstep_analysis_info(Ptr, u32, f32, f32, f32, u32, u32, u32, u32, u32) -> Ptr))

            .goes_by_address(&[0x00c8_5750,0x00cb_10d0,0x00c9_08c0,0x00cb_1090]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let log: Log = Rc::default();
                let vtable = e.mem.alloc(0x20);
                e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
                e.mem.set_u32(vtable + 0xc, ALLOCATE_SIZED_SLOT);
                e.mem.set_u32(vtable + 0x10, FREE_ARRAY_SLOT);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(ALLOCATE_SLOT, move |e, a| {
                    l.borrow_mut().push((4, a[1..].to_vec()));
                    Ret {
                        eax: e.mem.alloc(a[1]),
                        ..Ret::default()
                    }
                });
                let l = Rc::clone(&log);
                e.register_double(ALLOCATE_SIZED_SLOT, move |e, a| {
                    let asked = e.mem.u32(a[1]);
                    l.borrow_mut().push((0xc, vec![asked]));
                    e.mem.set_u32(a[1], asked + REPORTED_EXTRA);
                    Ret {
                        eax: e.mem.alloc(asked + REPORTED_EXTRA),
                        ..Ret::default()
                    }
                });
                let l = Rc::clone(&log);
                e.register_double(FREE_ARRAY_SLOT, move |_, a| {
                    l.borrow_mut().push((0x10, a[1..].to_vec()));
                    Ret::default()
                });
                e.register_double(STRING_LENGTH, move |e, a| {
                    let mut length = 0;
                    while e.mem.u8(a[0] + length) != 0 {
                        length += 1;
                    }
                    Ret {
                        eax: length,
                        ..Ret::default()
                    }
                });
                e.register_double(STRING_COPY, move |e, a| {
                    let mut at = 0;
                    loop {
                        let byte = e.mem.u8(a[1] + at);
                        e.mem.set_u8(a[0] + at, byte);
                        if byte == 0 {
                            break;
                        }
                        at += 1;
                    }
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                    regrow(e, a[1], a[2], a[3]);
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                    l.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                    let doubled = ((e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2).max(2);
                    regrow(e, a[1], doubled, a[2]);
                    Ret::default()
                });
                for address in [ADD_REFERENCE, REMOVE_REFERENCE] {
                    let l = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        l.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let (_log, _) = (log, allocator);
                let this = e.mem.alloc(INFO_SIZE);
                let name = text(e, b"x");
                let signalling = f32::from_bits(0x7f80_0001+case.word(0));
                args![this, 0u32, signalling, signalling, signalling, name, name, name, name, name]
                    .to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn container_destructor() {
        Diff::new(entry!(
            0x00e4_0fd0,
            hkafootstepanalysisinfo_dispatch::container_destructor(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let log: Log = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 4, ALLOCATE_SLOT);
            e.mem.set_u32(vtable + 0xc, ALLOCATE_SIZED_SLOT);
            e.mem.set_u32(vtable + 0x10, FREE_ARRAY_SLOT);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ALLOCATE_SLOT, move |e, a| {
                l.borrow_mut().push((4, a[1..].to_vec()));
                Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                }
            });
            let l = Rc::clone(&log);
            e.register_double(ALLOCATE_SIZED_SLOT, move |e, a| {
                let asked = e.mem.u32(a[1]);
                l.borrow_mut().push((0xc, vec![asked]));
                e.mem.set_u32(a[1], asked + REPORTED_EXTRA);
                Ret {
                    eax: e.mem.alloc(asked + REPORTED_EXTRA),
                    ..Ret::default()
                }
            });
            let l = Rc::clone(&log);
            e.register_double(FREE_ARRAY_SLOT, move |_, a| {
                l.borrow_mut().push((0x10, a[1..].to_vec()));
                Ret::default()
            });
            e.register_double(STRING_LENGTH, move |e, a| {
                let mut length = 0;
                while e.mem.u8(a[0] + length) != 0 {
                    length += 1;
                }
                Ret {
                    eax: length,
                    ..Ret::default()
                }
            });
            e.register_double(STRING_COPY, move |e, a| {
                let mut at = 0;
                loop {
                    let byte = e.mem.u8(a[1] + at);
                    e.mem.set_u8(a[0] + at, byte);
                    if byte == 0 {
                        break;
                    }
                    at += 1;
                }
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE, move |e, a| {
                l.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
                regrow(e, a[1], a[2], a[3]);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                l.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                let doubled = ((e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2).max(2);
                regrow(e, a[1], doubled, a[2]);
                Ret::default()
            });
            for address in [ADD_REFERENCE, REMOVE_REFERENCE] {
                let l = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    l.borrow_mut().push((address, a.to_vec()));
                    Ret::default()
                });
            }
            let (_log, _) = (log, allocator);
            let this = container(e, 4);
            let data = e.mem.u32(this + 8);
            e.mem.set_u32(data, 0x1111);
            e.mem.set_u32(data + 8, 0x2222);
            e.mem.set_u32(this + 0xc, 3 - case.word(0));
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkameshbinding_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_bounds::hkameshbinding_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const NOT_OWNED: u32 = 0x8000_0000;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const STRING_PTR_DESTRUCTOR: u32 = 0x00cb_0c00;

    const FREE_ARRAY_DOUBLE: u32 = 0x0900_0023;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    #[test]
    fn hka_mesh_binding_destructor() {
        Diff::new(entry!(
            0x00e3_4820,
            hkameshbinding_dispatch::hka_mesh_binding_destructor(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::default();
            let vtable = e.mem.alloc(0x20);
            e.mem.set_u32(vtable + 0x10, FREE_ARRAY_DOUBLE);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(FREE_ARRAY_DOUBLE, move |_, a| {
                l.borrow_mut().push((0x10, a[1..].to_vec()));
                Ret::default()
            });
            for address in [REMOVE_REFERENCE, STRING_PTR_DESTRUCTOR] {
                let l = Rc::clone(&log);
                e.register_double(address, move |_, a| {
                    l.borrow_mut().push((address, a.to_vec()));
                    Ret::default()
                });
            }
            let this = e.mem.alloc(0x30);

            let entries = e.mem.alloc(0x80);
            e.mem.set_u32(this + 0x20, entries);
            e.mem.set_u32(this + 0x24, 1);
            e.mem.set_u32(this + 0x28, 2);

            let inner = e.mem.alloc(0x30);
            let buffers = [e.mem.alloc(16), e.mem.alloc(16), e.mem.alloc(16)];
            for (index, (flags, size)) in [(5u32, 2u32), (NOT_OWNED | 7, 1), (3, 3)]
                .into_iter()
                .enumerate()
            {
                let at = inner + 12 * index as u32;
                e.mem.set_u32(at, buffers[index]);
                e.mem.set_u32(at + 4, size);
                e.mem.set_u32(at + 8, flags);
            }
            e.mem.set_u32(this + 0x14, inner);
            e.mem.set_u32(this + 0x18, 3);
            e.mem.set_u32(this + 0x1c, 4);
            e.mem.set_u32(this + 0x10, 0xaaaa);
            e.mem.set_u32(this + 8, 0xbbbb + case.word(0));
            args![this].to_vec()
        })
        .goes_by_address(&[0x00cb_0c00])
        .run()
        .assert_same();
    }
}
mod hkainterleaveduncompressedanimation_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_bounds::hkainterleaveduncompressedanimation_group;
    use engine_typed::havok::HAVOK;
    use std::rc::Rc;
    const NUM_FLOAT_TRACKS: u32 = 0x14;

    const NUM_TRANSFORM_TRACKS: u32 = 0x10;

    const ONES: u32 = 0x010e_c7f0;

    type Calls = crate::Observations<(u32, Vec<u32>)>;

    const SAMPLE_SLOT: u32 = 0x0900_0010;

    fn animation(e: &mut Engine, transforms: u32, floats: u32) -> u32 {
        let table = e.mem.alloc(0x80);
        e.mem.set_u32(table + 0x10, SAMPLE_SLOT);
        e.mem.set_u32(table + 0x28, 0x00e3_fd20);
        let this = e.mem.alloc(0x80);
        e.mem.set_u32(this, table);
        e.mem.set_u32(this + NUM_TRANSFORM_TRACKS, transforms);
        e.mem.set_u32(this + NUM_FLOAT_TRACKS, floats);
        this
    }

    fn transforms() -> Vec<[Vec4; 3]> {
        let upright: Vec4 = [0.0, 0.0, 0.0, 1.0];
        let sideways: Vec4 = [0.0, 0.0, 1.0, 0.0];
        let one: Vec4 = [1.0; 4];
        let two: Vec4 = [2.0; 4];
        vec![
            [[0.0; 4], upright, one],
            [[0.0; 4], upright, one],
            [[4.0, 8.0, 12.0, 16.0], upright, one],
            [[1.0, 2.0, 3.0, 4.0], upright, one],
            [[8.0, 16.0, 24.0, 32.0], upright, two],
            [[5.0, 6.0, 7.0, 8.0], sideways, two],
        ]
    }

    pub(crate) type Vec4 = [f32; 4];

    const TOTAL_FLOATS: u32 = 0x38;

    const TOTAL_TRANSFORMS: u32 = 0x2c;

    const FLOATS: u32 = 0x34;

    const GET_FRAME_AND_DELTA: u32 = 0x00e2_f7c0;

    const QUATERNION_STEP: u32 = 0x0056_11c0;

    const TRANSFORMS: u32 = 0x28;

    fn answer_frame(e: &mut Engine, calls: &Calls, frame: u32, delta: f32) {
        let log = Rc::clone(calls);
        e.register_double(GET_FRAME_AND_DELTA, move |e, a| {
            log.borrow_mut().push((GET_FRAME_AND_DELTA, a.to_vec()));
            e.mem.set_u32(a[2], frame);
            e.mem.set_f32(a[3], delta);
            Ret::default()
        });
    }

    fn output(e: &mut Engine, words: u32) -> u32 {
        let at = e.mem.alloc(4 * words);
        for word in 0..words {
            e.mem.set_u32(at + 4 * word, UNTOUCHED);
        }
        at
    }

    fn quaternion_step(e: &mut Engine, calls: &Calls) {
        let log = Rc::clone(calls);
        e.register_double(QUATERNION_STEP, move |e, a| {
            let seen = load_vec(e, a[0]);
            log.borrow_mut()
                .push((QUATERNION_STEP, seen.map(f32::to_bits).to_vec()));
            e.mem.set_f32(a[0], seen[0] + 100.0);
            Ret::default()
        });
    }

    fn samples(e: &mut Engine, anim: u32, transforms: &[[Vec4; 3]], floats: &[f32]) -> (u32, u32) {
        let transform_array = e.mem.alloc(48 * transforms.len() as u32 + 16);
        for (index, parts) in transforms.iter().enumerate() {
            for (part, vector) in parts.iter().enumerate() {
                store_vec(
                    e,
                    transform_array + 48 * index as u32 + 16 * part as u32,
                    *vector,
                );
            }
        }
        let float_array = e.mem.alloc(4 * floats.len() as u32 + 64);
        for (index, value) in floats.iter().enumerate() {
            e.mem.set_f32(float_array + 4 * index as u32, *value);
        }
        e.mem.set_u32(anim + TRANSFORMS, transform_array);
        e.mem
            .set_u32(anim + TOTAL_TRANSFORMS, transforms.len() as u32);
        e.mem.set_u32(anim + FLOATS, float_array);
        e.mem.set_u32(anim + TOTAL_FLOATS, floats.len() as u32);
        (transform_array, float_array)
    }

    fn track_list(e: &mut Engine, tracks: &[u16]) -> u32 {
        let at = e.mem.alloc(2 * tracks.len() as u32);
        for (index, track) in tracks.iter().enumerate() {
            e.mem.set_u16(at + 2 * index as u32, *track);
        }
        at
    }

    const UNTOUCHED: u32 = 0x4242_4242;

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    fn chunk_records(e: &mut Engine, anim: u32, transform_array: u32, floats: &[f32]) -> u32 {
        let chunks = e.mem.alloc(0x30);
        e.mem.set_u32(chunks, anim);
        e.mem.set_u32(chunks + 0xc, transform_array + 2 * 48);
        let block = e.mem.alloc(4 * floats.len() as u32 + 16);
        let data = block + 8;
        for (index, value) in floats.iter().enumerate() {
            e.mem.set_f32(data + 4 * index as u32, *value);
        }
        e.mem.set_u32(chunks + 0x18, data & !0xf);
        e.mem.set_u8(chunks + 0x20, (data & 0xf) as u8);
        chunks
    }

    const DURATION: u32 = 0xc;

    fn partial_scene(e: &mut Engine) -> u32 {
        let anim = animation(e, 2, 3);
        e.mem.set_f32(anim + DURATION, 2.0);
        let floats = [
            1.0,
            2.0,
            3.0,
            10.0,
            20.0,
            30.0,
            f32::from_bits(0x7f80_0001),
            24.0,
            34.0,
        ];
        samples(e, anim, &transforms(), &floats);
        anim
    }

    fn profile(e: &mut Engine) -> (u32, u32) {
        let stream = e.mem.alloc(0x20);
        let records = e.mem.alloc(0x100);
        e.mem.set_u32(stream + 4, records);
        e.mem.set_u32(stream + 0xc, records);
        e.set_global(PROFILE_SLOT, 3u32);
        e.register_double(TLS_GET_VALUE, move |_, a| {
            assert_eq!(a[0], 3);
            Ret {
                eax: stream,
                ..Ret::default()
            }
        });
        (stream, records)
    }

    const PROFILE_SLOT: u32 = 0x0126_835c;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    #[test]
    fn get_num_original_frames() {
        Diff::new(entry!(0x00e3_f990, hkainterleaveduncompressedanimation_group::get_num_original_frames(Ptr) -> i32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);
        for lane in 0..4 {
            e.mem.set_f32(ONES + 4 * lane, 1.0);
        }

        let anim = animation(e, 4, 3);
        e.mem.set_u32(anim + TOTAL_TRANSFORMS, 42);
        e.mem.set_u32(anim + TOTAL_FLOATS, 100+case.word(0));
args![anim].to_vec()
}).run().assert_same();
    }

    #[test]
    fn sample_individual_transform_tracks() {
        Diff::new(entry!(
            0x00e3_f9b0,
            hkainterleaveduncompressedanimation_group::sample_individual_transform_tracks(
                Ptr, f32, Ptr, u32, Ptr
            )
        ))
        .goes_by_address(&[0x00e2_f7c0, 0x0056_11c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
            }

            let calls: Calls = Rc::default();
            quaternion_step(e, &calls);
            answer_frame(e, &calls, 1, 0.25);
            let anim = animation(e, 2, 0);
            samples(e, anim, &transforms(), &[]);
            let tracks = track_list(e, &[1, 0xffff, 5, 0]);
            let out = output(e, 4 * 12);
            args![anim, 1.5f32 + case.word(0) as f32, tracks, 4u32, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn track_products_round_before_the_sum() {
        for (word, expected) in [(0x007f, 0x3fcf_3b63), (0x027f, 0x3fcf_3b64)] {
            let mut e = Engine::new();
            answer_frame(&mut e, &Rc::default(), 0, 0.3);
            let anim = animation(&mut e, 0, 1);
            samples(&mut e, anim, &[], &[2.3, 0.03]);
            let tracks = track_list(&mut e, &[0]);
            let out = output(&mut e, 1);
            let saved = engine_core::x87::control_word();
            engine_core::x87::set_control_word(word);
            hkainterleaveduncompressedanimation_group::sample_individual_float_tracks(
                &mut e,
                Ptr::new(anim),
                0.3,
                Ptr::new(tracks),
                1,
                Ptr::new(out),
            );
            let chunk_anim = animation(&mut e, 1, 1);
            let chunks = chunk_records(&mut e, chunk_anim, 0, &[2.3, 0.03, 2.3, 0.03, 2.3, 0.03]);
            let values = output(&mut e, 5);
            hkainterleaveduncompressedanimation_group::sample_partial_with_data_chunks(
                &mut e,
                0,
                0.3,
                0,
                0,
                5,
                values,
                Ptr::new(chunks),
                3,
            );
            engine_core::x87::set_control_word(saved);
            assert_eq!(e.mem.u32(out), expected);
            assert_eq!(e.mem.u32(values), expected);
            assert_eq!(e.mem.u32(values + 16), expected);
        }
    }

    #[test]
    fn sample_individual_float_tracks() {
        Diff::new(entry!(
            0x00e3_fb60,
            hkainterleaveduncompressedanimation_group::sample_individual_float_tracks(
                Ptr, f32, Ptr, u32, Ptr
            )
        ))
        .control_words(&[0x007f, 0x027f])
        .goes_by_address(&[0x00e2_f7c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
            }

            let calls: Calls = Rc::default();
            answer_frame(e, &calls, 1, if case.word(0) == 0 { 0.25 } else { 0.3 });
            let anim = animation(e, 0, 3);
            samples(
                e,
                anim,
                &[],
                &[1.0, 2.0, 3.0, 2.3, 20.0, 30.0, 0.03, 24.0, 34.0],
            );

            let tracks = track_list(e, &[1, 0, 0xffff, 7, 2]);
            let out = output(e, 5);
            args![anim, 1.5f32 + case.word(0) as f32, tracks, 5u32, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn get_data_chunks() {
        Diff::new(entry!(
            0x00e3_fd20,
            hkainterleaveduncompressedanimation_group::get_data_chunks(Ptr, u32, u32, Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
            }

            let anim = animation(e, 2, 3);
            e.mem.set_u32(anim + TRANSFORMS, 0x0123_4560);
            e.mem.set_u32(anim + FLOATS, 0x0123_4568);
            let out = e.mem.alloc(0x30);
            for offset in [8, 0x14, 0x20] {
                e.mem.set_u8(out + offset, 0xaa);
            }
            args![anim, 3u32, 0u32, out, 3u32 - case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn sample_partial_with_data_chunks() {
        Diff::new(entry!(
            0x00e3_fda0,
            hkainterleaveduncompressedanimation_group::sample_partial_with_data_chunks(
                u32, f32, u32, u32, u32, u32, Ptr, u32
            )
        ))
        .control_words(&[0x007f, 0x027f])
        .goes_by_address(&[0x0056_11c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
            }

            let calls: Calls = Rc::default();
            quaternion_step(e, &calls);
            let anim = animation(e, 2, 3);
            let (transform_array, _) = samples(e, anim, &transforms(), &[]);
            let chunks = chunk_records(
                e,
                anim,
                transform_array,
                &[2.3, 20.0, 30.0, 0.03, 24.0, 34.0, 40.0, 50.0],
            );
            let transforms_out = output(e, 24);
            let floats_out = output(e, 6);
            args![
                7u32,
                if case.word(0) == 0 { 0.25f32 } else { 0.3f32 },
                2u32,
                transforms_out,
                5u32,
                floats_out,
                chunks,
                3u32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn sample_partial_tracks() {
        Diff::new(entry!(
            0x00e3_ffc0,
            hkainterleaveduncompressedanimation_group::sample_partial_tracks(
                Ptr, f32, u32, u32, u32, u32, u32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            for lane in 0..4 {
                e.mem.set_f32(ONES + 4 * lane, 1.0);
            }

            let calls: Calls = Rc::default();
            answer_frame(e, &calls, 0, 0.0);
            let (_stream, _records) = profile(e);
            let anim = partial_scene(e);
            let transform_array = e.mem.u32(anim + TRANSFORMS);
            e.mem.set_u32(transform_array + 4 * 48 + 0x10, 0x7f80_0001);
            let time = [3.0f32, 2.0][case.word(0) as usize];
            let transforms_out = output(e, 24);
            let floats_out = output(e, 5);
            args![anim, time, 2u32, transforms_out, 4u32, floats_out, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkakeyframehierarchyutility_keyframe_limits {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_bounds::hkakeyframehierarchyutility_keyframe_limits;
    use engine_typed::havok::HAVOK;
    const ABS_MASK: u32 = 0x0101_7d10;

    const ELEMENT_FILL: u32 = 0x0126_7e30;

    const NEG_HALF_LANES: u32 = 0x010c_71e0;

    const ONE_LANES: u32 = 0x010e_c7f0;

    const SIGN_BITS: u32 = 0x010c_44d0;

    const TOLERANCE: u32 = 0x0101_7d00;

    const X87_SQRT: u32 = 0x00ec_6040;

    pub(crate) fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_u32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) type Vec4 = [f32; 4];

    fn read_vector(e: &Engine, at: u32) -> Vec4 {
        std::array::from_fn(|i| e.mem.f32(at + 4 * i as u32))
    }

    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;

    const QUATERNION_SET_SLERP: u32 = 0x00cb_2850;

    struct Rig {
        list: u32,
        cursor: u32,
        weights: u32,
        parent: u32,
        out: u32,
        bones: Vec<u32>,
    }

    fn rig(
        e: &mut Engine,
        parents: &[i16],
        indices: Option<&[i32]>,
        factors: Option<&[f32]>,
        weights: &[f32],
    ) -> Rig {
        let count = parents.len() as u32;
        let list = e.mem.alloc(0x20);
        let bones_array = e.mem.alloc(4 * count);
        let parent_array = e.mem.alloc(2 * count + 2);
        e.mem.set_u32(list, count);
        e.mem.set_u32(list + 4, bones_array);
        e.mem.set_u32(list + 8, parent_array);
        let mut bones = Vec::new();
        for (k, parent) in parents.iter().enumerate() {
            let bone = e.mem.alloc(0x200);
            e.mem.set_u32(bones_array + 4 * k as u32, bone);
            e.mem.set_u16(parent_array + 2 * k as u32, *parent as u16);
            bones.push(bone);
        }
        if let Some(indices) = indices {
            let array = e.mem.alloc(4 * count);
            for (k, index) in indices.iter().enumerate() {
                e.mem.set_u32(array + 4 * k as u32, *index as u32);
            }
            e.mem.set_u32(list + 0xc, array);
        }
        if let Some(factors) = factors {
            let array = e.mem.alloc(4 * count);
            for (k, factor) in factors.iter().enumerate() {
                e.mem.set_f32(array + 4 * k as u32, *factor);
            }
            e.mem.set_u32(list + 0x10, array);
        }
        let weights_base = e.mem.alloc(0x30 * weights.len() as u32);
        for (k, weight) in weights.iter().enumerate() {
            e.mem.set_f32(weights_base + 0x30 * k as u32, *weight);
        }
        let cursor = e.mem.alloc(0x30 * count);
        let parent = e.mem.alloc(0x30);
        store_vec(e, parent, [10.0, 0.0, 0.0, 1.0]);
        store_vec(e, parent + 0x10, [0.0, 0.0, 0.0, 1.0]);
        store_vec(e, parent + 0x20, [2.0, 2.0, 2.0, 1.0]);
        let out = e.mem.alloc(0x60 * count + 0x40);
        e.register_double(QUATERNION_SET_MUL, move |e, a| {
            let (p, q) = (read_vector(e, a[1]), read_vector(e, a[2]));
            store_vec(
                e,
                a[0],
                [
                    p[0] + 2.0 * q[0],
                    p[1] + 2.0 * q[1],
                    p[2] + 2.0 * q[2],
                    p[3] * q[3],
                ],
            );
            Ret::default()
        });
        e.register_double(QUATERNION_SET_SLERP, move |e, a| {
            let (p, q, t) = (
                read_vector(e, a[1]),
                read_vector(e, a[2]),
                f32::from_bits(a[3]),
            );
            store_vec(
                e,
                a[0],
                std::array::from_fn(|lane| p[lane] + t * (q[lane] - p[lane])),
            );
            Ret::default()
        });
        Rig {
            list,
            cursor,
            weights: weights_base,
            parent,
            out,
            bones,
        }
    }

    fn two_bones(e: &mut Engine, weights: &[f32], factors: Option<&[f32]>) -> Rig {
        let rig = rig(e, &[-1, 0], None, factors, weights);
        store_vec(e, rig.cursor, [1.0, 2.0, 3.0, 0.0]);
        store_vec(e, rig.cursor + 0x10, [0.0, 0.0, 0.0, 1.0]);
        store_vec(e, rig.cursor + 0x20, [1.0, 1.0, 1.0, 1.0]);
        store_vec(e, rig.cursor + 0x30, [0.0, 0.0, 5.0, 0.0]);
        store_vec(e, rig.cursor + 0x40, [0.5, 0.0, 0.0, 1.0]);
        store_vec(e, rig.cursor + 0x50, [3.0, 3.0, 3.0, 1.0]);
        store_vec(e, rig.bones[0] + 0x170, [7.0, 8.0, 9.0, 0.0]);
        store_vec(e, rig.bones[1] + 0x170, [0.0, 0.0, 1.0, 0.0]);
        rig
    }

    #[test]
    fn limit_vector_length() {
        Diff::new(entry!(
            0x00d6_b330,
            hkakeyframehierarchyutility_keyframe_limits::limit_vector_length(Ptr, f32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.register_double(X87_SQRT, |_, a| {
                let value = f64::from_bits((u64::from(a[1]) << 32) | u64::from(a[0]));
                Ret {
                    st0: value.sqrt(),
                    ..Ret::default()
                }
            });
            store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
            store_vec(e, ONE_LANES, [1.0; 4]);
            store_bits(e, SIGN_BITS, [0x8000_0000, 0, 0x8000_0000, 0]);
            store_vec(e, ELEMENT_FILL, [9.0, 8.0, 7.0, 6.0]);
            e.mem.set_f32(TOLERANCE, 0.001);
            store_bits(e, ABS_MASK, [0x7fff_ffff; 4]);
            let v = e.mem.alloc(16);
            store_vec(e, v, [3.0, 4.0, 0.0, 0.0]);
            args![v, 2.0f32 + case.word(0) as f32].to_vec()
        })
        .goes_by_address(&[0x00ec_6040])
        .run()
        .assert_same();
    }

    #[test]
    fn outer_limit_rounds_the_product_before_division() {
        for (word, expected) in [(0x007f, 0x3b34_e11c), (0x027f, 0x3b34_e11d)] {
            let mut e = Engine::new();
            let v = e.mem.alloc(16);
            store_vec(&mut e, v, [3., 4., 0., 0.]);
            let saved = engine_core::x87::control_word();
            engine_core::x87::set_control_word(word);
            hkakeyframehierarchyutility_keyframe_limits::calculate_limit_ratio(
                &mut e,
                Ptr::new(v),
                0.01,
                2.3,
            );
            engine_core::x87::set_control_word(saved);
            assert_eq!(e.mem.u32(v), expected);
        }
    }

    #[test]
    fn calculate_limit_ratio() {
        Diff::new(entry!(0x00d6_b3c0, hkakeyframehierarchyutility_keyframe_limits::calculate_limit_ratio(Ptr, f32, f32) -> f32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .control_words(&[0x007f, 0x027f])
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.register_double(X87_SQRT, |_, a| {
                    let value = f64::from_bits((u64::from(a[1]) << 32) | u64::from(a[0]));
                    Ret {
                        st0: value.sqrt(),
                        ..Ret::default()
                    }
                });
                store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
                store_vec(e, ONE_LANES, [1.0; 4]);
                store_bits(e, SIGN_BITS, [0x8000_0000, 0, 0x8000_0000, 0]);
                store_vec(e, ELEMENT_FILL, [9.0, 8.0, 7.0, 6.0]);
                e.mem.set_f32(TOLERANCE, 0.001);
                store_bits(e, ABS_MASK, [0x7fff_ffff; 4]);
                let v = e.mem.alloc(16);
                store_vec(e, v, [3.0, 4.0, 0.0, 0.0]);
                let (inner, outer) = [(2f32, 8f32), (5., 8.), (0.01, 2.3), (2., 5.)][case.word(0) as usize];
                args![v, inner, outer].to_vec()
            })
            .goes_by_address(&[0x00ec_6040])
            .run()
            .assert_same();
    }

    #[test]
    fn build_bone_transforms() {
        Diff::new(entry!(
            0x00d6_b510,
            hkakeyframehierarchyutility_keyframe_limits::build_bone_transforms(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.register_double(X87_SQRT, |_, a| {
                let value = f64::from_bits((u64::from(a[1]) << 32) | u64::from(a[0]));
                Ret {
                    st0: value.sqrt(),
                    ..Ret::default()
                }
            });
            store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
            store_vec(e, ONE_LANES, [1.0; 4]);
            store_bits(e, SIGN_BITS, [0x8000_0000, 0, 0x8000_0000, 0]);
            store_vec(e, ELEMENT_FILL, [9.0, 8.0, 7.0, 6.0]);
            e.mem.set_f32(TOLERANCE, 0.001);
            store_bits(e, ABS_MASK, [0x7fff_ffff; 4]);
            let rig = two_bones(e, &[1.0, 1.0 - case.word(0) as f32], None);
            args![rig.cursor, rig.list, rig.weights, rig.parent, rig.out].to_vec()
        })
        .goes_by_address(&[0x00c6_6320, 0x00cb_2850])
        .run()
        .assert_same();
    }

    #[test]
    fn calculate_rotation_difference() {
        Diff::new(entry!(
            0x00d6_bec0,
            hkakeyframehierarchyutility_keyframe_limits::calculate_rotation_difference(
                Ptr, Ptr, Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.register_double(X87_SQRT, |_, a| {
                let value = f64::from_bits((u64::from(a[1]) << 32) | u64::from(a[0]));
                Ret {
                    st0: value.sqrt(),
                    ..Ret::default()
                }
            });
            store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
            store_vec(e, ONE_LANES, [1.0; 4]);
            store_bits(e, SIGN_BITS, [0x8000_0000, 0, 0x8000_0000, 0]);
            store_vec(e, ELEMENT_FILL, [9.0, 8.0, 7.0, 6.0]);
            e.mem.set_f32(TOLERANCE, 0.001);
            store_bits(e, ABS_MASK, [0x7fff_ffff; 4]);
            let a = e.mem.alloc(16);
            let b = e.mem.alloc(16);
            let out = e.mem.alloc(16);
            store_vec(e, a, [0.0, 0.0, 0.0, 1.0]);
            store_vec(e, b, [0.5 + case.word(0) as f32, 0.0, 0.0, 1.0]);
            args![a, b, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkaabbutil_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_bounds::hkaabbutil_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    const HALF: u32 = 0x0101_6248;

    const HALF_DOUBLE: u32 = 0x0101_1588;

    const MIDDLE_ANGLE: u32 = 0x0103_b100;

    const ONES: u32 = 0x010e_c7f0;

    const QUARTER_DOUBLE: u32 = 0x0102_90b0;

    const SET_INVERSE: u32 = 0x00cb_21e0;

    const SET_ROTATION: u32 = 0x00cb_2d90;

    const SMALL_ANGLE: u32 = 0x010c_8150;

    const STEP_LAST_LANE: u32 = 0x010c_9240;

    const THREE: u32 = 0x0101_7718;

    const TWO_DOUBLE: u32 = 0x0101_1590;

    const ZERO: u32 = 0x0101_1d78;

    fn lanes(e: &Engine, at: u32) -> [f32; 4] {
        [0, 1, 2, 3].map(|i| e.mem.f32(at + 4 * i))
    }

    fn set_lanes(e: &mut Engine, at: u32, value: [f32; 4]) {
        for (i, lane) in value.into_iter().enumerate() {
            e.mem.set_f32(at + 4 * i as u32, lane);
        }
    }

    type Log = Rc<RefCell<Vec<(u32, u32, [f32; 4])>>>;

    #[test]
    fn hk_aabb_util_init_offset_aabb_input() {
        Diff::new(entry!(
            0x00cb_ec90,
            hkaabbutil_link::hk_aabb_util_init_offset_aabb_input(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00cb_21e0, 0x00cb_2d90])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let angle: f32 = 1.0;
            let inverse_duration: f32 = 0.0;

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            set_lanes(e, ONES, [1.0; 4]);
            e.mem.set_f32(ZERO, 0.0);
            e.mem.set_f32(THREE, 3.0);
            e.mem.set_f32(HALF, 0.5);
            e.mem.set_f64(SMALL_ANGLE, 0.392_699_092_626_571_66);
            e.mem.set_f64(MIDDLE_ANGLE, 0.785_398_185_253_143_3);
            e.mem.set_f64(HALF_DOUBLE, 0.5);
            e.mem.set_f64(TWO_DOUBLE, 2.0);
            e.mem.set_f64(QUARTER_DOUBLE, 0.25);
            e.mem.set_f32(STEP_LAST_LANE, 1.0824);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&log);
            e.register_double(SET_INVERSE, move |_, a| {
                sink.borrow_mut().push((SET_INVERSE, a[0], [0.0; 4]));
                Ret::default()
            });
            let sink = Rc::clone(&log);
            e.register_double(SET_ROTATION, move |e, a| {
                sink.borrow_mut().push((SET_ROTATION, a[0], lanes(e, a[1])));
                for (row, v) in [
                    [1.0f32, 0.0, 0.0, 0.0],
                    [0.0, 1.0, 0.0, 0.0],
                    [0.0, 0.0, 1.0, 0.0],
                ]
                .into_iter()
                .enumerate()
                {
                    set_lanes(e, a[0] + 0x10 * row as u32, v);
                }
                Ret::default()
            });
            let p = e.mem.alloc(0xa0);
            set_lanes(e, p + 0x40, [1.0, 2.0, 3.0, 0.0]);
            set_lanes(e, p + 0x50, [3.0, 2.0, 1.0, inverse_duration]);
            set_lanes(e, p + 0x60, [0.0, 0.0, 0.0, 1.0]);
            set_lanes(e, p + 0x70, [0.0, 0.0, 0.0, 1.0]);
            set_lanes(e, p + 0x80, [0.0; 4]);
            e.mem.set_f32(p + 0x9c, angle);
            let o = e.mem.alloc(0x200);
            let (_log, p, o) = (log, p, o);
            e.mem.set_u32(o + 0x110, 7 + case.word(0));
            args![p, o].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkakeyframehierarchyutility_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_bounds::hkakeyframehierarchyutility_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vec4 = [f32; 4];

    const ABS_MASK: u32 = 0x0101_7d10;

    const BONE_SET_POSITION: u32 = 0x0056_16d0;

    const BONE_SET_ROTATION: u32 = 0x0056_1800;

    const BONE_TRANSFORMS: u32 = 0x00d6_b510;

    const ELEMENT_FILL: u32 = 0x0126_7e30;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const NEG_HALF_LANES: u32 = 0x010c_71e0;

    const ONE_LANES: u32 = 0x010e_c7f0;

    const SIGN_BITS: u32 = 0x010c_44d0;

    const TOLERANCE: u32 = 0x0101_7d00;

    const X87_SQRT: u32 = 0x00ec_6040;

    fn control(e: &mut Engine, at: u32, kept: f32, gain: f32, limit: f32) {
        for (offset, value) in [
            (4, kept),
            (8, gain),
            (0xc, gain),
            (0x10, gain),
            (0x1c, gain),
            (0x14, limit),
            (0x18, limit),
            (0x20, limit),
            (0x24, limit),
            (0x28, 1.0),
            (0x2c, 1.0),
        ] {
            e.mem.set_f32(at + offset, value);
        }
    }

    fn key_rig(
        e: &mut Engine,
        count: u32,
        indices: Option<&[i32]>,
        factors: Option<&[f32]>,
    ) -> KeyRig {
        let list = e.mem.alloc(0x20);
        let bones_array = e.mem.alloc(4 * count);
        e.mem.set_u32(list, count);
        e.mem.set_u32(list + 4, bones_array);
        let mut bones = Vec::new();
        for k in 0..count {
            let bone = e.mem.alloc(0x200);
            e.mem.set_u32(bones_array + 4 * k, bone);
            put(e, bone + 0x160, [0.0, 0.0, 0.0, 1.0]);
            put(e, bone + 0x1b0, [4.0, 8.0, 12.0, 16.0]);
            put(e, bone + 0x1c0, [2.0; 4]);
            bones.push(bone);
        }
        if let Some(indices) = indices {
            let array = e.mem.alloc(4 * count);
            for (k, index) in indices.iter().enumerate() {
                e.mem.set_u32(array + 4 * k as u32, *index as u32);
            }
            e.mem.set_u32(list + 0xc, array);
        }
        if let Some(factors) = factors {
            let array = e.mem.alloc(4 * count);
            for (k, factor) in factors.iter().enumerate() {
                e.mem.set_f32(array + 4 * k as u32, *factor);
            }
            e.mem.set_u32(list + 0x10, array);
        }
        let target = e.mem.alloc(0x40);
        let transforms = e.mem.alloc(0x10);
        let state = e.mem.alloc(0x40 * count);
        e.mem.set_u32(target + 0x30, transforms);
        e.mem.set_u32(target + 0x34, state);
        let controls = e.mem.alloc(0x60);
        let router = e.mem.alloc(8);
        let arena = e.mem.alloc(0x400);
        e.mem.set_u32(router, arena);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let log: Log = Rc::default();
        let l = Rc::clone(&log);
        e.register_double(BONE_TRANSFORMS, move |e, a| {
            let cursor = e.mem.u32(router);
            l.borrow_mut()
                .push((BONE_TRANSFORMS, vec![a[0], a[1], a[2], a[3], a[4], cursor]));
            for k in 0..count {
                let base = a[4] + 0x60 * k;
                put(e, base, [1.0, 2.0, 3.0, 4.0]);
                put(e, base + 0x10, [0.0, 0.0, 0.0, 1.0]);
                put(e, base + 0x30, [2.0; 4]);
                put(e, base + 0x40, [0.0, 0.0, 0.0, 1.0]);
            }
            Ret::default()
        });
        for address in [BONE_SET_POSITION, BONE_SET_ROTATION] {
            let l = Rc::clone(&log);
            e.register_double(address, move |e, a| {
                let mut seen = vec![a[0]];
                seen.extend(bits(get(e, a[1])));
                l.borrow_mut().push((address, seen));
                Ret::default()
            });
        }
        KeyRig {
            list,
            target,
            controls,
        }
    }

    struct KeyRig {
        list: u32,
        target: u32,
        controls: u32,
    }

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn bits(v: Vec4) -> Vec<u32> {
        v.iter().map(|lane| lane.to_bits()).collect()
    }

    fn get(e: &Engine, at: u32) -> Vec4 {
        load_vec(e, at)
    }

    fn put(e: &mut Engine, at: u32, v: Vec4) {
        store_vec(e, at, v);
    }

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    pub(crate) fn store_bits(e: &mut Engine, addr: u32, v: [u32; 4]) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_u32(addr + 4 * lane as u32, value);
        }
    }

    pub(crate) fn store_vec(e: &mut Engine, addr: u32, v: Vec4) {
        for (lane, value) in v.into_iter().enumerate() {
            e.mem.set_f32(addr + 4 * lane as u32, value);
        }
    }

    #[test]
    fn apply_key_frame() {
        Diff::new(entry!(
            0x00d6_b8e0,
            hkakeyframehierarchyutility_link::apply_key_frame(f32, Ptr, Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.register(X87_SQRT, |_, a| {
                let value = f64::from_bits((u64::from(a[1]) << 32) | u64::from(a[0]));
                Ret {
                    st0: value.sqrt(),
                    ..Ret::default()
                }
            });
            store_vec(e, NEG_HALF_LANES, [-0.5; 4]);
            store_vec(e, ONE_LANES, [1.0; 4]);
            store_bits(e, SIGN_BITS, [0x8000_0000, 0, 0x8000_0000, 0]);
            store_vec(e, ELEMENT_FILL, [9.0, 8.0, 7.0, 6.0]);
            e.mem.set_f32(TOLERANCE, 0.001);
            store_bits(e, ABS_MASK, [0x7fff_ffff; 4]);

            let rig = key_rig(e, 1, None, None);

            control(e, rig.controls, 0.0, 0.0, 1000.0 + case.word(0) as f32);
            args![0.5f32, rig.target, rig.list, rig.controls, 0u32].to_vec()
        })
        .goes_by_address(&[0x00d6_b510, 0x00d6_b330, 0x00d6_bec0])
        .run()
        .assert_same();
    }
}
mod hkalookatiksolver_look_at {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_bounds::hkalookatiksolver_look_at;
    const ABSOLUTE_MASK: u32 = 0x0101_7d10;

    const COMPARE_TOLERANCE: u32 = 0x0101_7d00;

    const CRT_ARC_COSINE: u32 = 0x00ec_a1d0;

    const CRT_FIRST_TRIG: u32 = 0x00ec_9f70;

    const CRT_SECOND_TRIG: u32 = 0x00ec_a0a0;

    const CRT_SQUARE_ROOT: u32 = 0x00ec_6040;

    const HK_ARC_COSINE: u32 = 0x00c7_4a70;

    const MATRIX_TRANSPOSE: u32 = 0x00cd_4ba0;

    const MINIMUM_LENGTH: u32 = 0x0103_2980;

    const NEGATIVE_HALVES: u32 = 0x010c_71e0;

    const OPEN_LOWER_BOUND: u32 = 0x0104_e148;

    const OPEN_UPPER_BOUND: u32 = 0x0104_da48;

    const PAIR_ANGLE: u32 = 0x00ce_00f0;

    const PI_FLOAT: u32 = 0x0102_b3c8;

    const QUATERNION_ROLL: u32 = 0x00ce_0ca0;

    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;

    const RATIO_ANGLE: u32 = 0x00ce_0c40;

    const ROLL_FIRST_FACTOR: u32 = 0x0101_1590;

    const ROLL_SECOND_FACTOR: u32 = 0x0101_1588;

    const ROOT_HALF: u32 = 0x0101_6248;

    const ROOT_THREE: u32 = 0x0101_7718;

    const SET_AXIS_ANGLE: u32 = 0x00cb_2450;

    const UNIT_FLOAT: u32 = 0x0101_2068;

    const VECTOR_SET_MUL3: u32 = 0x00c7_f750;

    fn get(e: &Engine, address: u32) -> [f32; 4] {
        [0, 4, 8, 12].map(|offset| e.mem.f32(address + offset))
    }

    fn put(e: &mut Engine, address: u32, lanes: [f32; 4]) {
        for (lane, value) in lanes.into_iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, value);
        }
    }

    fn wide(a: &[u32]) -> f64 {
        f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32))
    }

    fn words(hex: &str) -> Vec<u32> {
        (0..hex.len() / 8)
            .map(|i| {
                u32::from_be_bytes(
                    u32::from_str_radix(&hex[i * 8..i * 8 + 8], 16)
                        .unwrap()
                        .to_le_bytes(),
                )
            })
            .collect()
    }

    #[test]
    fn hka_look_at_ik_solver_solve() {
        Diff::new(entry!(
            0x00ce_0290,
            hkalookatiksolver_look_at::hka_look_at_ik_solver_solve(Ptr, Ptr, Ptr, f32, Ptr, Ptr) -> Ptr
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e, case| head_turn(e,case.word(0) as f32))
        .goes_by_address(&[0x00cb_2450,0x00c7_4a70,0x00ce_0ca0,0x00c6_6320])
        .goes_by_address(&[0x00ec_9f70, 0x00ec_a1d0, 0x00ec_6040])
        .run()
        .assert_same();
    }

    fn head_turn(e: &mut Engine, weight: f32) -> Vec<u32> {
        e.map(0x0100_0000, 0x0030_0000);

        for lane in 0..4 {
            e.mem.set_f32(NEGATIVE_HALVES + 4 * lane, -0.5);
            e.mem.set_u32(ABSOLUTE_MASK + 4 * lane, 0x7fff_ffff);
        }
        e.set_global(ROOT_THREE, 3.0f32);
        e.set_global(ROOT_HALF, 0.5f32);
        e.set_global(UNIT_FLOAT, 1.0f32);
        e.set_global(PI_FLOAT, std::f32::consts::PI);
        e.set_global(OPEN_UPPER_BOUND, f32::MAX);
        e.set_global(OPEN_LOWER_BOUND, -f32::MAX);
        e.set_global(ROLL_FIRST_FACTOR, 0.0f64);
        e.set_global(ROLL_SECOND_FACTOR, 1.0f64);
        e.set_global(COMPARE_TOLERANCE, 0.001f32);
        e.mem.set_f64(MINIMUM_LENGTH, f64::from(0.0001f32));
        for address in [
            CRT_FIRST_TRIG,
            CRT_SECOND_TRIG,
            CRT_ARC_COSINE,
            CRT_SQUARE_ROOT,
        ] {
            e.register_double(address, move |_, a| {
                let value = wide(a);
                let answer = match address {
                    CRT_FIRST_TRIG => value.cos(),
                    CRT_SECOND_TRIG => value.sin(),
                    CRT_ARC_COSINE => value.acos(),
                    _ => value.sqrt(),
                };
                Ret {
                    st0: answer,
                    ..Ret::default()
                }
            });
        }
        e.register_double(RATIO_ANGLE, move |_, a| Ret {
            st0: f64::from(f32::from_bits(a[0])).asin(),
            ..Ret::default()
        });
        e.register_double(PAIR_ANGLE, move |_, a| Ret {
            st0: f64::from(f32::from_bits(a[0])).atan2(f64::from(f32::from_bits(a[1]))),
            ..Ret::default()
        });
        e.register_double(HK_ARC_COSINE, move |_, a| Ret {
            st0: f64::from(f32::from_bits(a[0])).acos(),
            ..Ret::default()
        });
        e.register_double(SET_AXIS_ANGLE, move |e, a| {
            let axis = get(e, a[1]);
            let half = f32::from_bits(a[2]) / 2.0;
            let (sine, cosine) = (half.sin(), half.cos());
            put(
                e,
                a[0],
                [axis[0] * sine, axis[1] * sine, axis[2] * sine, cosine],
            );
            Ret::default()
        });
        e.register_double(QUATERNION_SET_MUL, move |e, a| {
            let (p, q) = (get(e, a[1]), get(e, a[2]));
            put(
                e,
                a[0],
                [
                    p[3] * q[0] + p[0] * q[3] + p[1] * q[2] - p[2] * q[1],
                    p[3] * q[1] - p[0] * q[2] + p[1] * q[3] + p[2] * q[0],
                    p[3] * q[2] + p[0] * q[1] - p[1] * q[0] + p[2] * q[3],
                    p[3] * q[3] - p[0] * q[0] - p[1] * q[1] - p[2] * q[2],
                ],
            );
            Ret::default()
        });
        e.register_double(MATRIX_TRANSPOSE, move |e, a| {
            let columns = [0, 0x10, 0x20].map(|offset| get(e, a[1] + offset));
            for (row, offset) in [0u32, 0x10, 0x20].into_iter().enumerate() {
                put(
                    e,
                    a[0] + offset,
                    [columns[0][row], columns[1][row], columns[2][row], 0.0],
                );
            }
            Ret::default()
        });
        e.register_double(VECTOR_SET_MUL3, move |e, a| {
            let columns = [0, 0x10, 0x20].map(|offset| get(e, a[1] + offset));
            let v = get(e, a[2]);
            let lane =
                |i: usize| columns[0][i] * v[0] + columns[1][i] * v[1] + columns[2][i] * v[2];
            put(e, a[0], [lane(0), lane(1), lane(2), 0.0]);
            Ret::default()
        });
        e.register_double(QUATERNION_ROLL, |_, _| Ret::default());
        let setup = e.mem.alloc(0x40);
        let target = e.mem.alloc(0x10);
        let bone = e.mem.alloc(0x20);
        let result = e.mem.alloc(4);
        for (at, hex) in [
            (
                setup,
                "1f8b3a3bbcff7f3f031cc335e0ff7fbf8c97a43fbb745b3f00000000000000006d8a413d0b5e733f3aff9cbef3c562bf920a863fe07ccd1a80fe9812d0fd9812",
            ),
            (target, "44a20e3f25a0cb40804434410d961fc0"),
            (
                bone,
                "4ff51c3eb02f0a3f3ae23641304d5e3e90182bbd547736bf94465b3daeb7323f",
            ),
        ] {
            for (i, w) in words(hex).into_iter().enumerate() {
                e.mem.set_u32(at + 4 * i as u32, w);
            }
        }

        args![result, setup, target, weight, bone, 0u32].to_vec()
    }
}
mod hkaabbtreequeryutils_movement {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_bounds::hkaabbtreequeryutils_movement;
    use std::cell::RefCell;
    use std::rc::Rc;
    #[derive(Clone, Copy, PartialEq)]
    enum Kind {
        Narrow,
        Float16,
        Wide,
    }

    enum Shape {
        Inner {
            children: [u32; 2],
            next: Option<u32>,
        },
        Leaf {
            data: u32,
            next: Option<u32>,
        },
    }

    const ACTIVE_RAY_LANES: u32 = 0x0126_8460;

    const BIG_VECTOR: u32 = 0x010c_d670;

    const NODE_AT_FLOAT16: u32 = 0x00d1_bb40;

    const RAY_BITS: u32 = 0x010c_92e0;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const BIG: f32 = 1.0e30;

    const FREE_ARRAY: u32 = 0x00cc_0010;

    const HIT_FUNCTION: u32 = 0x00cc_0204;

    type Log = crate::Observations<(u32, Vec<u32>)>;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    struct Setup<'a> {
        e: &'a mut Engine,

        answers: Rc<RefCell<Vec<f64>>>,
    }

    fn grow_array(e: &mut Engine, array: u32, capacity: u32, element: u32) {
        let bytes = capacity * element;
        let data = e.mem.alloc(bytes.max(4));
        let old = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        if old != 0 {
            for at in 0..size * element {
                let byte = e.mem.u8(old + at);
                e.mem.set_u8(data + at, byte);
            }
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
    }

    fn new_array(e: &mut Engine, capacity: u32, element: u32) -> u32 {
        let header = e.mem.alloc(12);
        let data = e.mem.alloc(capacity * element);
        e.mem.set_u32(header, data);
        e.mem.set_u32(header + 8, capacity);
        header
    }

    fn p(address: u32) -> Ptr {
        Ptr::new(address)
    }

    fn stride(kind: Kind) -> u32 {
        match kind {
            Kind::Narrow => 0x14,
            Kind::Float16 | Kind::Wide => 0x30,
        }
    }

    pub(crate) const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    pub(crate) const CAPACITY_MASK: u32 = 0x3fff_ffff;

    pub(crate) const FLOAT_ONE: u32 = 0x0101_2068;

    pub(crate) const FLOAT_ZERO: u32 = 0x0101_1d78;

    pub(crate) const NODE_AT_NARROW: u32 = 0x00d9_a4d0;

    pub(crate) const NODE_AT_WIDE: u32 = 0x00d9_a4c0;

    pub(crate) const ONES_VECTOR: u32 = 0x010c_7170;

    pub(crate) const ZERO_VECTOR: u32 = 0x0126_7e30;

    const LEAVES: [Leaf; 2] = [([0.0; 3], [2.0; 3], 111), ([10.0; 3], [12.0; 3], 222)];

    fn query_box(e: &mut Engine, min: [f32; 3], max: [f32; 3]) -> u32 {
        let at = e.mem.alloc(0x20);
        for (lane, (low, high)) in min.iter().zip(max.iter()).enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, *low);
            e.mem.set_f32(at + 0x10 + 4 * lane as u32, *high);
        }
        at
    }

    fn three_node_tree(e: &mut Engine, kind: Kind, leaves: [Leaf; 2]) -> u32 {
        let tree = new_tree(e, kind, 3);
        let min: [f32; 3] = std::array::from_fn(|lane| leaves[0].0[lane].min(leaves[1].0[lane]));
        let max: [f32; 3] = std::array::from_fn(|lane| leaves[0].1[lane].max(leaves[1].1[lane]));
        let root = node_of(e, tree, kind, 0);
        let shape = Shape::Inner {
            children: [1, 2],
            next: None,
        };
        write_node(e, kind, root, min, max, shape);
        for (index, leaf) in leaves.iter().enumerate() {
            let node = node_of(e, tree, kind, 1 + index as u32);
            let next = if index == 0 { Some(2) } else { None };
            let shape = Shape::Leaf { data: leaf.2, next };
            write_node(e, kind, node, leaf.0, leaf.1, shape);
        }
        tree
    }

    type Leaf = ([f32; 3], [f32; 3], u32);

    fn new_tree(e: &mut Engine, kind: Kind, nodes: u32) -> u32 {
        let tree = e.mem.alloc(0x80);
        let storage = e.mem.alloc(stride(kind) * nodes);
        e.mem.set_u32(tree + 0x1c, storage);
        e.mem.set_u32(tree + 0x10, storage);
        e.mem.set_u32(tree + 0x14, 0);
        for lane in 0..4u32 {
            e.mem.set_f32(tree + 0x70 + 4 * lane, 1.0 / 32768.0);
        }
        tree
    }

    fn node_of(e: &Engine, tree: u32, kind: Kind, index: u32) -> u32 {
        e.mem.u32(tree + 0x1c) + stride(kind) * index
    }

    fn write_node(
        e: &mut Engine,
        kind: Kind,
        node: u32,
        min: [f32; 3],
        max: [f32; 3],
        shape: Shape,
    ) {
        set_bounds(e, kind, node, min, max);
        let (next, leaf) = match shape {
            Shape::Inner { next, .. } => (next, false),
            Shape::Leaf { next, .. } => (next, true),
        };
        match kind {
            Kind::Narrow => {
                e.mem
                    .set_u16(node + 0x12, next.map_or(0x7fff, |n| n as u16));
                e.mem.set_u16(node + 0x10, if leaf { 0x8000 } else { 0 });
                match shape {
                    Shape::Inner { children, .. } => {
                        e.mem.set_u16(node + 0xc, children[0] as u16);
                        e.mem.set_u16(node + 0xe, children[1] as u16);
                    }
                    Shape::Leaf { data, .. } => e.mem.set_u32(node + 0xc, data),
                }
            }
            Kind::Float16 => {
                e.mem
                    .set_u16(node + 0x26, next.map_or(0x7fff, |n| n as u16));
                e.mem.set_u16(node + 0x24, if leaf { 0x8000 } else { 0 });
                match shape {
                    Shape::Inner { children, .. } => {
                        e.mem.set_u16(node + 0x20, children[0] as u16);
                        e.mem.set_u16(node + 0x22, children[1] as u16);
                    }
                    Shape::Leaf { data, .. } => e.mem.set_u32(node + 0x20, data),
                }
            }
            Kind::Wide => {
                e.mem.set_u32(node + 0x2c, next.unwrap_or(0x7fff_ffff));
                e.mem
                    .set_u32(node + 0x28, if leaf { 0x8000_0000 } else { 0 });
                match shape {
                    Shape::Inner { children, .. } => {
                        e.mem.set_u32(node + 0x20, children[0]);
                        e.mem.set_u32(node + 0x24, children[1]);
                    }
                    Shape::Leaf { data, .. } => e.mem.set_u32(node + 0x20, data),
                }
            }
        }
    }

    fn set_bounds(e: &mut Engine, kind: Kind, node: u32, min: [f32; 3], max: [f32; 3]) {
        for (lane, (low, high)) in min.iter().zip(max.iter()).enumerate() {
            let lane = lane as u32;
            match kind {
                Kind::Narrow => {
                    e.mem.set_u16(node + 2 * lane, *high as u16);
                    e.mem.set_u16(node + 6 + 2 * lane, *low as u16);
                }
                Kind::Float16 | Kind::Wide => {
                    e.mem.set_f32(node + 4 * lane, *low);
                    e.mem.set_f32(node + 0x10 + 4 * lane, *high);
                }
            }
        }
    }

    fn new_collector(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x10);
        e.mem.set_u32(vtable + 4, HIT_FUNCTION);
        let object = e.mem.alloc(8);
        e.mem.set_u32(object, vtable);
        object
    }

    fn ray_setup(e: &mut Engine) -> Setup<'_> {
        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(FLOAT_ZERO, 0.0);
        e.mem.set_f32(FLOAT_ONE, 1.0);
        for lane in 0..4u32 {
            e.mem.set_f32(ZERO_VECTOR + 4 * lane, 0.0);
            e.mem.set_f32(ONES_VECTOR + 4 * lane, 1.0);
            e.mem.set_f32(BIG_VECTOR + 4 * lane, BIG);
            e.mem.set_u32(RAY_BITS + 4 * lane, 1 << lane);
        }
        for set in 0..16u32 {
            for lane in 0..4u32 {
                let word = if (set >> lane) & 1 != 0 {
                    0xffff_ffff
                } else {
                    0
                };
                e.mem.set_u32(ACTIVE_RAY_LANES + 16 * set + 4 * lane, word);
            }
        }
        let log: Log = Rc::default();
        let vtable = e.mem.alloc(0x20);
        let alloc = e.mem.alloc(0x10);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(alloc, vtable);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
        e.mem.set_u32(router + 0x10, alloc);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let free_log = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            free_log.borrow_mut().push((FREE_ARRAY, a.to_vec()));
            Ret::default()
        });
        let reserve_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            reserve_log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            grow_array(e, a[1], a[2], a[3]);
            Ret::default()
        });
        let more_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            more_log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let capacity = ((e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2).max(4);
            grow_array(e, a[1], capacity, a[2]);
            Ret::default()
        });
        for (address, stride, narrow_index) in [
            (NODE_AT_NARROW, 0x14, true),
            (NODE_AT_FLOAT16, 0x30, true),
            (NODE_AT_WIDE, 0x30, false),
        ] {
            let node_log = Rc::clone(&log);
            e.register_double(address, move |e, a| {
                node_log.borrow_mut().push((address, a.to_vec()));
                let index = if narrow_index {
                    u32::from(a[1] as u16)
                } else {
                    a[1]
                };
                Ret {
                    eax: e.mem.u32(a[0]).wrapping_add(index.wrapping_mul(stride)),
                    ..Ret::default()
                }
            });
        }
        let answers: Rc<RefCell<Vec<f64>>> = Rc::default();
        let hit_log = Rc::clone(&log);
        let hit_answers = Rc::clone(&answers);
        e.register_double(HIT_FUNCTION, move |_, a| {
            let call = hit_log
                .borrow()
                .iter()
                .filter(|(at, _)| *at == HIT_FUNCTION)
                .count();
            hit_log.borrow_mut().push((HIT_FUNCTION, a.to_vec()));
            let list = hit_answers.borrow();
            let answer = list.get(call).or(list.last()).copied().unwrap_or(0.0);
            Ret {
                eax: u32::from(answer == 1.0),
                st0: answer,
                ..Ret::default()
            }
        });
        Setup { e, answers }
    }

    fn vector(e: &mut Engine, lanes: [f32; 4]) -> u32 {
        let at = e.mem.alloc(16);
        for (lane, value) in lanes.iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, *value);
        }
        at
    }

    fn ray_vectors(e: &mut Engine, y: f32) -> (u32, u32) {
        (
            vector(e, [-5.0, y, 1.0, 0.0]),
            vector(e, [20.0, y, 1.0, 0.0]),
        )
    }

    fn padded_ray_block(e: &mut Engine, y: f32, extra: [f32; 4]) -> u32 {
        let at = e.mem.alloc(0x30);
        for (lane, value) in [-5.0, y, 1.0, 0.0].iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, *value);
        }
        for (lane, value) in [20.0, y, 1.0, 0.0].iter().enumerate() {
            e.mem.set_f32(at + 0x10 + 4 * lane as u32, *value);
        }
        for (lane, value) in extra.iter().enumerate() {
            e.mem.set_f32(at + 0x20 + 4 * lane as u32, *value);
        }
        at
    }

    fn four_rays(e: &mut Engine, y: [f32; 4], active: u32) -> u32 {
        let at = e.mem.alloc(0x70);
        let lanes = [([-5.0; 4], [0.04; 4]), (y, [BIG; 4]), ([1.0; 4], [BIG; 4])];
        for (axis, (origin, inverse)) in lanes.iter().enumerate() {
            for (lane, (o, inv)) in origin.iter().zip(inverse.iter()).enumerate() {
                let slot = 16 * axis as u32 + 4 * lane as u32;
                e.mem.set_f32(at + slot, *o);
                e.mem.set_f32(at + 0x30 + slot, *inv);
            }
        }
        e.mem.set_u32(at + 0x60, active);
        at
    }

    const RAY_LEAVES: [Leaf; 2] = [
        ([0.0; 3], [2.0; 3], 111),
        ([10.0, 0.0, 0.0], [12.0, 2.0, 2.0], 222),
    ];

    #[test]
    fn cast_ray_narrow() {
        Diff::new(entry!(
            0x00d1_bd00,
            hkaabbtreequeryutils_movement::cast_ray_narrow(Ptr, Ptr, Ptr, Ptr, f32)
        ))
        .allow_nan_payloads()
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let s = ray_setup(e);
            let kind = Kind::Narrow;
            let tree = three_node_tree(s.e, kind, RAY_LEAVES);
            let (origin, target) = ray_vectors(s.e, 1.0);
            let collector = new_collector(s.e);
            s.answers.replace(vec![0.5]);
            args![
                tree,
                origin,
                target,
                collector,
                1.0f32 - case.word(0) as f32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn cast_four_rays_narrow() {
        Diff::new(entry!(
            0x00d1_bfa0,
            hkaabbtreequeryutils_movement::cast_four_rays_narrow(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let s = ray_setup(e);
            let kind = Kind::Narrow;
            let tree = three_node_tree(s.e, kind, RAY_LEAVES);
            let root = node_of(s.e, tree, kind, 0);
            let rays = four_rays(s.e, [1.0, 1.0, 5.0, 1.0], 15);
            let collectors = s.e.mem.alloc(16);
            for lane in 0..4u32 {
                let obj = new_collector(s.e);
                s.e.mem.set_u32(collectors + 4 * lane, obj);
            }
            let fractions = vector(s.e, [1.0; 4]);
            s.answers.replace(vec![2.0 - case.word(0) as f64]);
            args![tree, root, 0, rays, collectors, fractions].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn cast_padded_ray_narrow() {
        Diff::new(entry!(0x00d1_c2b0, hkaabbtreequeryutils_movement::cast_padded_ray_narrow(Ptr, u32, Ptr, Ptr, f32, Ptr, i32) -> u32)).allow_nan_payloads().inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{let s=ray_setup(e);let kind=Kind::Narrow;let tree=three_node_tree(s.e,kind,RAY_LEAVES);let ray=padded_ray_block(s.e,1.0,[0.0;4]);args![tree,0,ray,0,case.word(0) as f32,0,0].to_vec()}).run().assert_same();
    }

    #[test]
    fn cast_four_rays_float16() {
        Diff::new(entry!(
            0x00d1_ca00,
            hkaabbtreequeryutils_movement::cast_four_rays_float16(Ptr, Ptr, Ptr, Ptr, Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let s = ray_setup(e);
            let kind = Kind::Float16;
            let tree = three_node_tree(s.e, kind, RAY_LEAVES);
            let root = node_of(s.e, tree, kind, 0);
            let rays = four_rays(s.e, [1.0, 1.0, 5.0, 1.0], 15);
            let collectors = s.e.mem.alloc(16);
            for lane in 0..4u32 {
                let obj = new_collector(s.e);
                s.e.mem.set_u32(collectors + 4 * lane, obj);
            }
            let fractions = vector(s.e, [1.0; 4]);
            s.answers.replace(vec![2.0 - case.word(0) as f64]);
            args![tree, root, 0, rays, collectors, fractions].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn cast_padded_ray_float16() {
        Diff::new(entry!(0x00d1_cc50, hkaabbtreequeryutils_movement::cast_padded_ray_float16(Ptr, u32, Ptr, Ptr, f32, Ptr, i32) -> u32)).allow_nan_payloads().inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{let s=ray_setup(e);let kind=Kind::Float16;let tree=three_node_tree(s.e,kind,RAY_LEAVES);let ray=padded_ray_block(s.e,1.0,[0.0;4]);args![tree,0,ray,0,case.word(0) as f32,0,0].to_vec()}).run().assert_same();
    }

    #[test]
    fn query_aabb_float16() {
        Diff::new(entry!(0x00d1_ce50, hkaabbtreequeryutils_movement::query_aabb_float16(Ptr, Ptr, Ptr, Ptr, Ptr, i32) -> u32)).allow_nan_payloads().inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{let s=ray_setup(e);let kind=Kind::Float16;let tree=three_node_tree(s.e,kind,RAY_LEAVES);let query=query_box(s.e,[-1.0;3],[3.0;3]);let buf=s.e.mem.alloc(16);let cursor=s.e.mem.alloc(4);s.e.mem.set_u32(cursor,buf);args![tree,query,0,0,cursor,4-case.word(0)].to_vec()}).run().assert_same();
    }

    #[test]
    fn cast_ray_wide() {
        Diff::new(entry!(
            0x00d1_d0b0,
            hkaabbtreequeryutils_movement::cast_ray_wide(Ptr, Ptr, Ptr, Ptr, f32)
        ))
        .allow_nan_payloads()
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let s = ray_setup(e);
            let kind = Kind::Wide;
            let tree = three_node_tree(s.e, kind, RAY_LEAVES);
            let (origin, target) = ray_vectors(s.e, 1.0);
            let collector = new_collector(s.e);
            s.answers.replace(vec![0.5]);
            args![
                tree,
                origin,
                target,
                collector,
                1.0f32 - case.word(0) as f32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn query_aabb_wide() {
        Diff::new(entry!(0x00d1_d240, hkaabbtreequeryutils_movement::query_aabb_wide(Ptr, Ptr, Ptr, Ptr, Ptr, i32) -> u32)).allow_nan_payloads().inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{let s=ray_setup(e);let kind=Kind::Wide;let tree=three_node_tree(s.e,kind,RAY_LEAVES);let query=query_box(s.e,[-1.0;3],[3.0;3]);let buf=s.e.mem.alloc(16);let cursor=s.e.mem.alloc(4);s.e.mem.set_u32(cursor,buf);args![tree,query,0,0,cursor,4-case.word(0)].to_vec()}).run().assert_same();
    }

    #[test]
    fn query_aabb_narrow_applies_scale_and_offset() {
        Diff::new(entry!(0x00d1_c560, hkaabbtreequeryutils_movement::query_aabb_narrow_applies_scale_and_offset(Ptr, Ptr, Ptr, Ptr, Ptr, i32) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(FLOAT_ZERO, 0.0);
        e.mem.set_f32(FLOAT_ONE, 1.0);
        for lane in 0..4u32 {
            e.mem.set_f32(ZERO_VECTOR + 4 * lane, 0.0);
            e.mem.set_f32(ONES_VECTOR + 4 * lane, 1.0);
            e.mem.set_f32(BIG_VECTOR + 4 * lane, BIG);
            e.mem.set_u32(RAY_BITS + 4 * lane, 1 << lane);
        }
        for set in 0..16u32 {
            for lane in 0..4u32 {
                let word = if (set >> lane) & 1 != 0 {
                    0xffff_ffff
                } else {
                    0
                };
                e.mem.set_u32(ACTIVE_RAY_LANES + 16 * set + 4 * lane, word);
            }
        }
        let log: Log = Rc::default();
        let vtable = e.mem.alloc(0x20);
        let alloc = e.mem.alloc(0x10);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(alloc, vtable);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
        e.mem.set_u32(router + 0x10, alloc);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let free_log = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            free_log.borrow_mut().push((FREE_ARRAY, a.to_vec()));
            Ret::default()
        });
        let reserve_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            reserve_log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            grow_array(e, a[1], a[2], a[3]);
            Ret::default()
        });
        let more_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            more_log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let capacity = ((e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2).max(4);
            grow_array(e, a[1], capacity, a[2]);
            Ret::default()
        });
        for (address, stride, narrow_index) in [
            (NODE_AT_NARROW, 0x14, true),
            (NODE_AT_FLOAT16, 0x30, true),
            (NODE_AT_WIDE, 0x30, false),
        ] {
            let node_log = Rc::clone(&log);
            e.register_double(address, move |e, a| {
                node_log.borrow_mut().push((address, a.to_vec()));
                let index = if narrow_index {
                    u32::from(a[1] as u16)
                } else {
                    a[1]
                };
                Ret {
                    eax: e.mem.u32(a[0]).wrapping_add(index.wrapping_mul(stride)),
                    ..Ret::default()
                }
            });
        }
        let answers: Rc<RefCell<Vec<f64>>> = Rc::default();
        let hit_log = Rc::clone(&log);
        let hit_answers = Rc::clone(&answers);
        e.register_double(HIT_FUNCTION, move |_, a| {
            let call = hit_log
                .borrow()
                .iter()
                .filter(|(at, _)| *at == HIT_FUNCTION)
                .count();
            hit_log.borrow_mut().push((HIT_FUNCTION, a.to_vec()));
            let list = hit_answers.borrow();
            let answer = list.get(call).or(list.last()).copied().unwrap_or(0.0);
            Ret {
                eax: u32::from(answer == 1.0),
                st0: answer,
                ..Ret::default()
            }
        });
        let s = Setup { e,
            answers,
        };
        let tree = three_node_tree(s.e, Kind::Narrow, LEAVES);
        s.e.mem.set_f32(tree + 0x40, 100.0);

        let query = query_box(s.e, [-99.0, 1.0, 1.0], [-98.5, 3.0, 3.0]);
        let buffer = s.e.mem.alloc(16);
        let cursor = s.e.mem.alloc(4);
        s.e.mem.set_u32(cursor, buffer);
args![p(tree), p(query), p(0), p(0), p(cursor), 9-case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_aabb_tree_query_utils_query_tree_collision_uint() {
        Diff::new(entry!(0x00d1_d5a0, hkaabbtreequeryutils_movement::hk_aabb_tree_query_utils_query_tree_collision_uint(Ptr, Ptr, Ptr) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(FLOAT_ZERO, 0.0);
        e.mem.set_f32(FLOAT_ONE, 1.0);
        for lane in 0..4u32 {
            e.mem.set_f32(ZERO_VECTOR + 4 * lane, 0.0);
            e.mem.set_f32(ONES_VECTOR + 4 * lane, 1.0);
            e.mem.set_f32(BIG_VECTOR + 4 * lane, BIG);
            e.mem.set_u32(RAY_BITS + 4 * lane, 1 << lane);
        }
        for set in 0..16u32 {
            for lane in 0..4u32 {
                let word = if (set >> lane) & 1 != 0 {
                    0xffff_ffff
                } else {
                    0
                };
                e.mem.set_u32(ACTIVE_RAY_LANES + 16 * set + 4 * lane, word);
            }
        }
        let log: Log = Rc::default();
        let vtable = e.mem.alloc(0x20);
        let alloc = e.mem.alloc(0x10);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(alloc, vtable);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
        e.mem.set_u32(router + 0x10, alloc);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let free_log = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            free_log.borrow_mut().push((FREE_ARRAY, a.to_vec()));
            Ret::default()
        });
        let reserve_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            reserve_log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            grow_array(e, a[1], a[2], a[3]);
            Ret::default()
        });
        let more_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            more_log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let capacity = ((e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2).max(4);
            grow_array(e, a[1], capacity, a[2]);
            Ret::default()
        });
        for (address, stride, narrow_index) in [
            (NODE_AT_NARROW, 0x14, true),
            (NODE_AT_FLOAT16, 0x30, true),
            (NODE_AT_WIDE, 0x30, false),
        ] {
            let node_log = Rc::clone(&log);
            e.register_double(address, move |e, a| {
                node_log.borrow_mut().push((address, a.to_vec()));
                let index = if narrow_index {
                    u32::from(a[1] as u16)
                } else {
                    a[1]
                };
                Ret {
                    eax: e.mem.u32(a[0]).wrapping_add(index.wrapping_mul(stride)),
                    ..Ret::default()
                }
            });
        }
        let answers: Rc<RefCell<Vec<f64>>> = Rc::default();
        let hit_log = Rc::clone(&log);
        let hit_answers = Rc::clone(&answers);
        e.register_double(HIT_FUNCTION, move |_, a| {
            let call = hit_log
                .borrow()
                .iter()
                .filter(|(at, _)| *at == HIT_FUNCTION)
                .count();
            hit_log.borrow_mut().push((HIT_FUNCTION, a.to_vec()));
            let list = hit_answers.borrow();
            let answer = list.get(call).or(list.last()).copied().unwrap_or(0.0);
            Ret {
                eax: u32::from(answer == 1.0),
                st0: answer,
                ..Ret::default()
            }
        });
        let s = Setup { e,
            answers,
        };

        let a = three_node_tree(s.e, Kind::Wide, LEAVES);
        let b = three_node_tree(
            s.e,
            Kind::Wide,
            [([1.0; 3], [3.0; 3], 5), ([20.0; 3], [22.0; 3], 6)],
        );
        let pairs = new_array(s.e, 4+case.word(0), 8);
args![p(a), p(b), p(pairs)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_aabb_tree_query_utils_query_tree_collision_ov2_uint() {
        Diff::new(entry!(0x00d1_d890, hkaabbtreequeryutils_movement::hk_aabb_tree_query_utils_query_tree_collision_ov2_uint(Ptr, Ptr, Ptr) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f32(FLOAT_ZERO, 0.0);
        e.mem.set_f32(FLOAT_ONE, 1.0);
        for lane in 0..4u32 {
            e.mem.set_f32(ZERO_VECTOR + 4 * lane, 0.0);
            e.mem.set_f32(ONES_VECTOR + 4 * lane, 1.0);
            e.mem.set_f32(BIG_VECTOR + 4 * lane, BIG);
            e.mem.set_u32(RAY_BITS + 4 * lane, 1 << lane);
        }
        for set in 0..16u32 {
            for lane in 0..4u32 {
                let word = if (set >> lane) & 1 != 0 {
                    0xffff_ffff
                } else {
                    0
                };
                e.mem.set_u32(ACTIVE_RAY_LANES + 16 * set + 4 * lane, word);
            }
        }
        let log: Log = Rc::default();
        let vtable = e.mem.alloc(0x20);
        let alloc = e.mem.alloc(0x10);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(alloc, vtable);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
        e.mem.set_u32(router + 0x10, alloc);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let free_log = Rc::clone(&log);
        e.register_double(FREE_ARRAY, move |_, a| {
            free_log.borrow_mut().push((FREE_ARRAY, a.to_vec()));
            Ret::default()
        });
        let reserve_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            reserve_log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));
            grow_array(e, a[1], a[2], a[3]);
            Ret::default()
        });
        let more_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
            more_log.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
            let capacity = ((e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2).max(4);
            grow_array(e, a[1], capacity, a[2]);
            Ret::default()
        });
        for (address, stride, narrow_index) in [
            (NODE_AT_NARROW, 0x14, true),
            (NODE_AT_FLOAT16, 0x30, true),
            (NODE_AT_WIDE, 0x30, false),
        ] {
            let node_log = Rc::clone(&log);
            e.register_double(address, move |e, a| {
                node_log.borrow_mut().push((address, a.to_vec()));
                let index = if narrow_index {
                    u32::from(a[1] as u16)
                } else {
                    a[1]
                };
                Ret {
                    eax: e.mem.u32(a[0]).wrapping_add(index.wrapping_mul(stride)),
                    ..Ret::default()
                }
            });
        }
        let answers: Rc<RefCell<Vec<f64>>> = Rc::default();
        let hit_log = Rc::clone(&log);
        let hit_answers = Rc::clone(&answers);
        e.register_double(HIT_FUNCTION, move |_, a| {
            let call = hit_log
                .borrow()
                .iter()
                .filter(|(at, _)| *at == HIT_FUNCTION)
                .count();
            hit_log.borrow_mut().push((HIT_FUNCTION, a.to_vec()));
            let list = hit_answers.borrow();
            let answer = list.get(call).or(list.last()).copied().unwrap_or(0.0);
            Ret {
                eax: u32::from(answer == 1.0),
                st0: answer,
                ..Ret::default()
            }
        });
        let s = Setup { e,
            answers,
        };
        let a = three_node_tree(s.e, Kind::Wide, LEAVES);
        let b = three_node_tree(
            s.e,
            Kind::Wide,
            [([1.0; 3], [3.0; 3], 5), ([20.0-case.word(0) as f32; 3], [22.0; 3], 6)],
        );
        let collector = new_collector(s.e);
        let _a_leaf1 = node_of(s.e, a, Kind::Wide, 1);
        let _b_leaf1 = node_of(s.e, b, Kind::Wide, 1);
args![p(a),
            p(b),
            p(collector)].to_vec()
}).run().assert_same();
    }
}
mod hkaanimation_movement {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_bounds::hkaanimation_movement;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const NO_WRAP: u32 = 0x0104_e140;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const STRING_ASSIGN: u32 = 0x00cb_0c30;

    const STRING_COPY_CONSTRUCT: u32 = 0x00cb_0bd0;

    const STRING_DESTRUCT: u32 = 0x00cb_0c00;

    const TRACK_COPY_CONSTRUCT: u32 = 0x00e4_e420;

    const TRACK_DESTRUCT: u32 = 0x00df_b5a0;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    type Log = crate::Observations<(u32, Vec<u32>)>;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    struct Setup<'a> {
        e: &'a mut Engine,
    }

    fn p(address: u32) -> Ptr {
        Ptr::new(address)
    }

    fn source_animation(s: &mut Setup, tracks: &[&[f32]]) -> u32 {
        let source = animation(s.e, 4.5, tracks);
        s.e.mem.set_u32(source + 8, 0x1111);
        s.e.mem.set_u32(source + 0x10, 7);
        s.e.mem.set_u32(source + 0x14, 3);
        source
    }

    fn animation(e: &mut Engine, duration: f32, tracks: &[&[f32]]) -> u32 {
        let this = e.mem.alloc(0x40);
        let array = e.mem.alloc(0x10 * tracks.len() as u32 + 0x10);
        for (index, times) in tracks.iter().enumerate() {
            fill_track(e, array + 0x10 * index as u32, times);
        }
        e.mem.set_f32(this + 0xc, duration);
        e.mem.set_u32(this + 0x1c, array);
        e.mem.set_u32(this + 0x20, tracks.len() as u32);
        this
    }

    fn fill_track(e: &mut Engine, track: u32, times: &[f32]) {
        let data = e.mem.alloc(8 * times.len() as u32 + 8);
        for (index, time) in times.iter().enumerate() {
            e.mem.set_f32(data + 8 * index as u32, *time);
            e.mem
                .set_u32(data + 8 * index as u32 + 4, 0x7000 + index as u32);
        }
        e.mem.set_u32(track + 4, data);
        e.mem.set_u32(track + 8, times.len() as u32);
        e.mem.set_u32(track + 0xc, times.len() as u32);
    }

    fn annotation_track(e: &mut Engine, name: u32, times: &[f32]) -> u32 {
        let track = e.mem.alloc(0x10);
        e.mem.set_u32(track, name);
        fill_track(e, track, times);
        track
    }

    #[test]
    fn hka_animation_hka_animation() {
        Diff::new(entry!(0x00e2_f500, hkaanimation_movement::hka_animation_hka_animation(Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00c8_5750,0x00c9_08c0,0x00e4_e420]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f64(NO_WRAP, -3.0e38);
        let log: Log = Rc::default();
        let alloc = e.mem.alloc(0x10);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, alloc);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        for address in [
            ADD_REFERENCE,
            REMOVE_REFERENCE,
            TRACK_DESTRUCT,
            TRACK_COPY_CONSTRUCT,
            STRING_ASSIGN,
            STRING_DESTRUCT,
            STRING_COPY_CONSTRUCT,
        ] {
            let log = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        let reserve_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            reserve_log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));

            let (array, capacity, element) = (a[1], a[2], a[3]);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            let size = e.mem.u32(array + 4);
            if old != 0 {
                for at in 0..size * element {
                    let byte = e.mem.u8(old + at);
                    e.mem.set_u8(data + at, byte);
                }
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let mut s = Setup { e };
        let source = source_animation(&mut s, &[&[1.0], &[2.0, 3.0]]);
        s.e.mem.set_u32(source + 0x18, 0x5000+case.word(0));
        let this = s.e.mem.alloc(0x40);
args![p(this), p(source)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn track_assign_into_an_empty_track_constructs_every_annotation() {
        Diff::new(entry!(0x00e2_f680, hkaanimation_movement::track_assign_into_an_empty_track_constructs_every_annotation(Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00c8_5750,0x00c9_08c0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{



        e.map(0x0100_0000, 0x0030_0000);
        e.mem.set_f64(NO_WRAP, -3.0e38);
        let log: Log = Rc::default();
        let alloc = e.mem.alloc(0x10);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, alloc);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        for address in [
            ADD_REFERENCE,
            REMOVE_REFERENCE,
            TRACK_DESTRUCT,
            TRACK_COPY_CONSTRUCT,
            STRING_ASSIGN,
            STRING_DESTRUCT,
            STRING_COPY_CONSTRUCT,
        ] {
            let log = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        let reserve_log = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            reserve_log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));

            let (array, capacity, element) = (a[1], a[2], a[3]);
            let data = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            let size = e.mem.u32(array + 4);
            if old != 0 {
                for at in 0..size * element {
                    let byte = e.mem.u8(old + at);
                    e.mem.set_u8(data + at, byte);
                }
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
        let s = Setup { e };
        let source = annotation_track(s.e, 0x6001, &[1.0, 2.0+case.word(0) as f32]);
        let this = annotation_track(s.e, 0x6002, &[]);
        s.e.mem.set_u32(this + 4, 0);
        s.e.mem.set_u32(this + 0xc, 0x8000_0000);
args![p(this), p(source)].to_vec()
}).goes_by_address(&[0x00cb_0c30, 0x00cb_0bd0])
.run().assert_same();
    }
}
mod hkaanimation_numeric {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_bounds::hkaanimation_numeric;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const NO_WRAP: u32 = 0x0104_e140;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const STRING_ASSIGN: u32 = 0x00cb_0c30;

    const STRING_COPY_CONSTRUCT: u32 = 0x00cb_0bd0;

    const STRING_DESTRUCT: u32 = 0x00cb_0c00;

    const TRACK_COPY_CONSTRUCT: u32 = 0x00e4_e420;

    const TRACK_DESTRUCT: u32 = 0x00df_b5a0;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    type Log = crate::Observations<(u32, Vec<u32>)>;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn animation(e: &mut Engine, duration: f32, tracks: &[&[f32]]) -> u32 {
        let this = e.mem.alloc(0x40);
        let array = e.mem.alloc(0x10 * tracks.len() as u32 + 0x10);
        for (index, times) in tracks.iter().enumerate() {
            fill_track(e, array + 0x10 * index as u32, times);
        }
        e.mem.set_f32(this + 0xc, duration);
        e.mem.set_u32(this + 0x1c, array);
        e.mem.set_u32(this + 0x20, tracks.len() as u32);
        this
    }

    fn p(address: u32) -> Ptr {
        Ptr::new(address)
    }

    fn fill_track(e: &mut Engine, track: u32, times: &[f32]) {
        let data = e.mem.alloc(8 * times.len() as u32 + 8);
        for (index, time) in times.iter().enumerate() {
            e.mem.set_f32(data + 8 * index as u32, *time);
            e.mem
                .set_u32(data + 8 * index as u32 + 4, 0x7000 + index as u32);
        }
        e.mem.set_u32(track + 4, data);
        e.mem.set_u32(track + 8, times.len() as u32);
        e.mem.set_u32(track + 0xc, times.len() as u32);
    }

    #[test]
    fn hka_animation_get_num_annotations() {
        Diff::new(
            entry!(0x00e2_f280, hkaanimation_numeric::hka_animation_get_num_annotations(Ptr, f32, f32) -> i32),
        )
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f64(NO_WRAP, -3.0e38);
                let log: Log = Rc::default();
                let alloc = e.mem.alloc(0x10);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, alloc);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                for address in [
                    ADD_REFERENCE,
                    REMOVE_REFERENCE,
                    TRACK_DESTRUCT,
                    TRACK_COPY_CONSTRUCT,
                    STRING_ASSIGN,
                    STRING_DESTRUCT,
                    STRING_COPY_CONSTRUCT,
                ] {
                    let log = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        log.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let reserve_log = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    reserve_log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));

                    let (array, capacity, element) = (a[1], a[2], a[3]);
                    let data = e.mem.alloc(capacity * element);
                    let old = e.mem.u32(array);
                    let size = e.mem.u32(array + 4);
                    if old != 0 {
                        for at in 0..size * element {
                            let byte = e.mem.u8(old + at);
                            e.mem.set_u8(data + at, byte);
                        }
                    }
                    e.mem.set_u32(array, data);
                    e.mem.set_u32(array + 8, capacity);
                    Ret::default()
                });

                let this = animation(
                    e,
                    10.0,
                    &[&[0.5, 1.0, 2.5, 3.0, 5.0, f32::NAN], &[2.0, 9.0]],
                );
                args![p(this), 1.0f32+case.word(0) as f32, 2.0f32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hka_animation_get_annotations() {
        Diff::new(
            entry!(0x00e2_f3e0, hkaanimation_numeric::hka_animation_get_annotations(Ptr, f32, f32, Ptr, u32) -> u32),
        )
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.mem.set_f64(NO_WRAP, -3.0e38);
                let log: Log = Rc::default();
                let alloc = e.mem.alloc(0x10);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, alloc);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                for address in [
                    ADD_REFERENCE,
                    REMOVE_REFERENCE,
                    TRACK_DESTRUCT,
                    TRACK_COPY_CONSTRUCT,
                    STRING_ASSIGN,
                    STRING_DESTRUCT,
                    STRING_COPY_CONSTRUCT,
                ] {
                    let log = Rc::clone(&log);
                    e.register_double(address, move |_, a| {
                        log.borrow_mut().push((address, a.to_vec()));
                        Ret::default()
                    });
                }
                let reserve_log = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE, move |e, a| {
                    reserve_log.borrow_mut().push((ARRAY_RESERVE, a.to_vec()));

                    let (array, capacity, element) = (a[1], a[2], a[3]);
                    let data = e.mem.alloc(capacity * element);
                    let old = e.mem.u32(array);
                    let size = e.mem.u32(array + 4);
                    if old != 0 {
                        for at in 0..size * element {
                            let byte = e.mem.u8(old + at);
                            e.mem.set_u8(data + at, byte);
                        }
                    }
                    e.mem.set_u32(array, data);
                    e.mem.set_u32(array + 8, capacity);
                    Ret::default()
                });
                let this = animation(e, 10.0, &[&[0.5, 1.5], &[2.0, 4.0], &[2.5]]);
                let out = e.mem.alloc(12 * 8);
                args![p(this), 1.0f32+case.word(0) as f32, 2.0f32, p(out), 8].to_vec()
            })
            .goes_by_address(&[0x00cb_0c30])
            .run()
            .assert_same();
    }
}
mod hkablockdecode_packed_samples {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_bounds::hkablockdecode_packed_samples;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hk_block_decode() {
        Diff::new(entry!(0x00e5_1a60, hkablockdecode_packed_samples::hk_block_decode(u32, Ptr, Ptr, u32) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let source = e.mem.alloc(32);
                e.mem.set_u32(source, 0x3f80_0000);
                e.mem.set_u8(source + 4, 0x52);
                e.mem.set_u32(source + 5, 0xa54c_3281);
                let header = e.mem.alloc(16);
                e.mem.set_u32(header, 4);
                e.mem.set_u32(header + 4, 3);
                e.mem.set_u32(header + 8, 1);
                let dest = e.mem.alloc(64);
                args![source, header, dest, 8u32-case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkadelta_packed_samples {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_bounds::hkadelta_packed_samples;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hk_inverse_delta_transform() {
        Diff::new(entry!(
            0x00e5_92a0,
            hkadelta_packed_samples::hk_inverse_delta_transform(Ptr, u32)
        ))
        .family(&HAVOK)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let values = e.mem.alloc(48);
            for (i, v) in (0u32..).zip([1.0f32, 0.5, -1.0, 2.0, 3.0, -0.5, 6.0]) {
                e.mem.set_f32(values + 4 * i, v);
            }
            // Exercise both operand orders with signaling NaNs and equal payloads.
            for (i, bits) in (7u32..).zip([
                0xffc0_0002,
                0x7f80_1234,
                0x7fc0_0002,
                0xffc0_2222,
                0x7fc0_2222,
            ]) {
                e.mem.set_u32(values + 4 * i, bits);
            }
            args![values, 12u32 - case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkaexpandreal_packed_samples {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_bounds::hkaexpandreal_packed_samples;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hk_expand_real() {
        Diff::new(entry!(
            0x00e5_1660,
            hkaexpandreal_packed_samples::hk_expand_real(Ptr, Ptr, Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_u8(0x0126_ef84, 1);
            e.mem.set_f64(0x0101_1588, 0.5);
            e.mem.set_f32(0x010e_c8a0, 1.0 / 255.0);
            let header = e.mem.alloc(16);
            e.mem.set_u8(header, 8);
            e.mem.set_u8(header + 1, 1);
            e.mem.set_f32(header + 4, 3.0);
            e.mem.set_f32(header + 8, -2.0);
            let source = e.mem.alloc(16);
            e.mem.set_f32(source, 1.5);
            e.mem.set_u32(source + 4, 0xff80_0100);
            let out = e.mem.alloc(32);
            args![source, header, out, 5u32 - case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkadefaultanimatedreferenceframe_reference_frame {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_bounds::hkadefaultanimatedreferenceframe_reference_frame;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const ANGLE_LOWER_LIMIT: u32 = 0x0101_ff58;

    const ANGLE_PERIOD: u32 = 0x0101_ff48;

    const ANGLE_UPPER_LIMIT: u32 = 0x0101_ff40;

    const CONJUGATE_MASK: u32 = 0x010c_4c00;

    const FLOAT_TO_INT: u32 = 0x00ec_62c0;

    const MISALIGNMENT_LIMIT: u32 = 0x0101_3ea4;

    const NEGATIVE_HALF_VECTOR: u32 = 0x010c_71e0;

    const ONES_INTERPOLATION: u32 = 0x010e_c7f0;

    const SET_AXIS_ANGLE: u32 = 0x00cb_2450;

    const SIGN_MASK: u32 = 0x010c_44d0;

    const THREE_LANE_MASK: u32 = 0x010c_4c10;

    const TWO_POW_32: u32 = 0x0109_9378;

    fn store_lanes(e: &mut Engine, at: u32, lanes: Vec4) {
        for (lane, value) in lanes.into_iter().enumerate() {
            e.mem
                .set_u32(at.wrapping_add(4 * lane as u32), value.to_bits());
        }
    }

    type Calls = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn install_float_to_int(e: &mut Engine, calls: &Calls, forced: Option<u32>) {
        logged(e, calls, FLOAT_TO_INT, move |_, a| {
            let value = f64::from_bits(u64::from(a[0]) | (u64::from(a[1]) << 32));
            let eax = match forced {
                Some(index) => index,
                None if value.is_nan() => 0x8000_0000,
                None => value as i32 as u32,
            };
            Ret {
                eax,
                ..Ret::default()
            }
        });
    }

    fn keyed_object(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x40);
        let keys = e.mem.alloc(5 * 16);
        for index in 0..5u32 {
            let i = index as f32;
            put(e, keys + 16 * index, [i, 10.0 * i, 100.0 * i, i / 4.0]);
        }
        e.mem.set_f32(this + 0x30, 4.0);
        e.mem.set_u32(this + 0x34, keys);
        e.mem.set_u32(this + 0x38, 5);
        this
    }

    fn logged(
        e: &mut Engine,
        calls: &Calls,
        address: u32,
        mut body: impl FnMut(&mut Engine, &[u32]) -> Ret + 'static,
    ) {
        let calls = Rc::clone(calls);
        e.register_double(address, move |e, a| {
            calls.borrow_mut().push((address, a.to_vec()));
            body(e, a)
        });
    }

    fn pi() -> f64 {
        f64::from_bits(0x4009_21fb_6000_0000)
    }

    fn tau() -> f64 {
        f64::from_bits(0x4019_21fb_6000_0000)
    }

    fn put(e: &mut Engine, at: u32, lanes: Vec4) {
        store_lanes(e, at, lanes);
    }

    pub(crate) type Vec4 = [f32; 4];

    pub(crate) const FLOAT_ONE: u32 = 0x0101_2068;

    pub(crate) const ONES_VECTOR: u32 = 0x010c_7170;

    fn options_record(e: &mut Engine, flags: [u8; 4]) -> u32 {
        let record = e.mem.alloc(0x40);
        for (index, flag) in flags.into_iter().enumerate() {
            e.mem.set_u8(record + 0x10 + index as u32, flag);
        }
        put(e, record + 0x20, [1.0, 0.0, 0.0, 0.0]);
        put(e, record + 0x30, [0.0, 1.0, 0.0, 0.0]);
        record
    }

    const QUATERNION_MUL: u32 = 0x00c6_6320;

    const REFERENCE_FRAME_SLOT: u32 = 0xc;

    fn framed_object(e: &mut Engine, calls: &Calls) -> u32 {
        let this = e.mem.alloc(0x40);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(this, vtable);
        e.mem
            .set_u32(vtable + REFERENCE_FRAME_SLOT, REFERENCE_FRAME);
        e.mem.set_f32(this + 0x30, 4.0);
        logged(e, calls, REFERENCE_FRAME, |e, a| {
            let time = f32::from_bits(a[1]);
            let frame = if time == 4.0 {
                [
                    [10.0, 4.0, 7.0, 0.0],
                    [0.0, 0.0, 1.0, 0.0],
                    [2.0, 2.0, 2.0, 0.0],
                ]
            } else {
                [
                    [time, 2.0 * time, 3.0 * time, 0.0],
                    [0.0, 0.0, 0.0, 1.0],
                    [1.0, 1.0, 1.0, 0.0],
                ]
            };
            for (part, lanes) in frame.into_iter().enumerate() {
                put(e, a[2] + 0x10 * part as u32, lanes);
            }
            Ret::default()
        });
        this
    }

    fn install_mul(e: &mut Engine) {
        e.register_double(QUATERNION_MUL, |e, a| {
            let product = quaternion_product(get(e, a[1]), get(e, a[2]));
            put(e, a[0], product);
            Ret::default()
        });
    }

    const REFERENCE_FRAME: u32 = 0x00e4_1100;

    fn get(e: &Engine, at: u32) -> Vec4 {
        load_vec(e, at)
    }

    fn quaternion_product(a: Vec4, b: Vec4) -> Vec4 {
        [
            a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
            a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
            a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
            a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
        ]
    }

    pub(crate) fn load_vec(e: &Engine, addr: u32) -> Vec4 {
        std::array::from_fn(|lane| e.mem.f32(addr + 4 * lane as u32))
    }

    const MESSAGE_SINK: u32 = 0x0126_8360;

    const PROJECT: u32 = 0x00e4_1220;

    const QUATERNION_PAIR_OP: u32 = 0x00c7_4ac0;

    const SAMPLER: u32 = 0x00e4_1bf0;

    const STREAM_CONSTRUCT: u32 = 0x00cb_1600;

    const STREAM_DESTRUCT: u32 = 0x00cc_00e0;

    const STREAM_WRITE_FLOAT: u32 = 0x00cc_0320;

    const STREAM_WRITE_STRING: u32 = 0x00cc_01c0;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    type Pairs = Rc<RefCell<Vec<(Vec4, Vec4)>>>;

    const SINK_FUNCTION: u32 = 0x0070_0001;

    type Views = Rc<RefCell<Vec<(Vec4, Vec4)>>>;

    fn results(count: usize) -> Vec<Vec4> {
        (0..count)
            .map(|n| [n as f32 + 1.0, 0.0, 0.0, 0.0])
            .collect()
    }

    const FIRST_LANE_BASE: u32 = 0x010c_7160;

    const QUATERNION_THUNK: u32 = 0x0056_11c0;

    fn track_of_three(e: &mut Engine) -> u32 {
        let base = e.mem.alloc(3 * 0x30);
        let entries: [[Vec4; 3]; 3] = [
            [[0.0; 4], [0.0, 0.0, 0.0, 1.0], [1.0, 1.0, 1.0, 0.0]],
            [
                [2.0, 4.0, 6.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [3.0, 3.0, 3.0, 0.0],
            ],
            [
                [4.0, 8.0, 12.0, 0.0],
                [0.0, 0.0, -1.0, 0.0],
                [5.0, 5.0, 5.0, 0.0],
            ],
        ];
        for (index, entry) in entries.iter().enumerate() {
            for (part, lanes) in entry.iter().enumerate() {
                put(e, base + 0x30 * index as u32 + 0x10 * part as u32, *lanes);
            }
        }
        base
    }

    #[test]
    fn hka_default_animated_reference_frame_get_reference_frame() {
        Diff::new(entry!(0x00e4_1100, hkadefaultanimatedreferenceframe_reference_frame::hka_default_animated_reference_frame_get_reference_frame(Ptr, f32, Ptr)))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                for lane in 0..4u32 {
                    let at = 4 * lane;
                    let three = if lane < 3 { u32::MAX } else { 0 };
                    e.mem.set_f32(ONES_INTERPOLATION + at, 1.0);
                    e.mem.set_f32(ONES_VECTOR + at, 1.0);
                    e.mem.set_f32(NEGATIVE_HALF_VECTOR + at, -0.5);
                    e.mem.set_u32(SIGN_MASK + at, 0x8000_0000);
                    e.mem.set_u32(CONJUGATE_MASK + at, three & 0x8000_0000);
                    e.mem.set_u32(THREE_LANE_MASK + at, three);
                }
                e.mem.set_f32(FLOAT_ONE, 1.0);
                e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
                e.mem.set_f32(MISALIGNMENT_LIMIT, 0.01);
                e.mem.set_f64(ANGLE_UPPER_LIMIT, pi());
                e.mem.set_f64(ANGLE_PERIOD, tau());
                e.mem.set_f64(ANGLE_LOWER_LIMIT, -pi());
                let calls: Calls = Rc::default();
                logged(e, &calls, SET_AXIS_ANGLE, |_, _| Ret::default());
                install_float_to_int(e, &calls, None);
                let this = keyed_object(e);
                let out = e.mem.alloc(0x30);
                args![this, 2.5f32+case.word(0) as f32, out].to_vec()
            })
            .goes_by_address(&[0x00cb_2450]).goes_by_address(&[0x00ec_62c0])
            .run()
            .assert_same();
    }

    #[test]
    fn hka_default_animated_reference_frame_project() {
        Diff::new(entry!(0x00e4_1220, hkadefaultanimatedreferenceframe_reference_frame::hka_default_animated_reference_frame_project(Ptr, Ptr, Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                for lane in 0..4u32 {
                    let at = 4 * lane;
                    let three = if lane < 3 { u32::MAX } else { 0 };
                    e.mem.set_f32(ONES_INTERPOLATION + at, 1.0);
                    e.mem.set_f32(ONES_VECTOR + at, 1.0);
                    e.mem.set_f32(NEGATIVE_HALF_VECTOR + at, -0.5);
                    e.mem.set_u32(SIGN_MASK + at, 0x8000_0000);
                    e.mem.set_u32(CONJUGATE_MASK + at, three & 0x8000_0000);
                    e.mem.set_u32(THREE_LANE_MASK + at, three);
                }
                e.mem.set_f32(FLOAT_ONE, 1.0);
                e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
                e.mem.set_f32(MISALIGNMENT_LIMIT, 0.01);
                e.mem.set_f64(ANGLE_UPPER_LIMIT, pi());
                e.mem.set_f64(ANGLE_PERIOD, tau());
                e.mem.set_f64(ANGLE_LOWER_LIMIT, -pi());
                let options = options_record(e, [1, 1, 1, 0]);
                let vector = e.mem.alloc(0x20);
                put(e, vector, [2.0, -3.0+case.word(0) as f32, 4.0, 0.0]);
                let previous = e.mem.alloc(0x10);
                let out = e.mem.alloc(0x10);
                put(e, out, [9.0; 4]);
                args![options, vector, previous, out].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hka_default_animated_reference_frame_get_delta_reference_frame() {
        Diff::new(entry!(0x00e4_13d0, hkadefaultanimatedreferenceframe_reference_frame::hka_default_animated_reference_frame_get_delta_reference_frame(Ptr, f32, f32, i32, Ptr)))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                for lane in 0..4u32 {
                    let at = 4 * lane;
                    let three = if lane < 3 { u32::MAX } else { 0 };
                    e.mem.set_f32(ONES_INTERPOLATION + at, 1.0);
                    e.mem.set_f32(ONES_VECTOR + at, 1.0);
                    e.mem.set_f32(NEGATIVE_HALF_VECTOR + at, -0.5);
                    e.mem.set_u32(SIGN_MASK + at, 0x8000_0000);
                    e.mem.set_u32(CONJUGATE_MASK + at, three & 0x8000_0000);
                    e.mem.set_u32(THREE_LANE_MASK + at, three);
                }
                e.mem.set_f32(FLOAT_ONE, 1.0);
                e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
                e.mem.set_f32(MISALIGNMENT_LIMIT, 0.01);
                e.mem.set_f64(ANGLE_UPPER_LIMIT, pi());
                e.mem.set_f64(ANGLE_PERIOD, tau());
                e.mem.set_f64(ANGLE_LOWER_LIMIT, -pi());
                let calls: Calls = Rc::default();
                let this = framed_object(e, &calls);
                install_mul(e);
                let out = e.mem.alloc(0x30);

                args![this, 0.5f32, 1.0f32, 1i32-case.word(0) as i32, out].to_vec()
            })
            .goes_by_address(&[0x00c6_6320]).run()
            .assert_same();
    }

    #[test]
    fn hka_default_animated_reference_frame_hka_default_animated_reference_frame() {
        Diff::new(entry!(0x00e4_1830, hkadefaultanimatedreferenceframe_reference_frame::hka_default_animated_reference_frame_hka_default_animated_reference_frame(Ptr, Ptr) -> Ptr))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                for lane in 0..4u32 {
                    let at = 4 * lane;
                    let three = if lane < 3 { u32::MAX } else { 0 };
                    e.mem.set_f32(ONES_INTERPOLATION + at, 1.0);
                    e.mem.set_f32(ONES_VECTOR + at, 1.0);
                    e.mem.set_f32(NEGATIVE_HALF_VECTOR + at, -0.5);
                    e.mem.set_u32(SIGN_MASK + at, 0x8000_0000);
                    e.mem.set_u32(CONJUGATE_MASK + at, three & 0x8000_0000);
                    e.mem.set_u32(THREE_LANE_MASK + at, three);
                }
                e.mem.set_f32(FLOAT_ONE, 1.0);
                e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
                e.mem.set_f32(MISALIGNMENT_LIMIT, 0.01);
                e.mem.set_f64(ANGLE_UPPER_LIMIT, pi());
                e.mem.set_f64(ANGLE_PERIOD, tau());
                e.mem.set_f64(ANGLE_LOWER_LIMIT, -pi());
                let count_c = 4u32;
                let count_4 = 4u32;
                let flag = case.word(0) as u8;
                let results = &results(5);
                let calls: Calls = Rc::default();
                let alloc = e.mem.alloc(0x10);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, alloc);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                logged(e, &calls, ARRAY_RESERVE, |e, a| {
                    let data = e.mem.alloc(a[2] * a[3]);
                    e.mem.set_u32(a[1], data);
                    e.mem.set_u32(a[1] + 8, a[2]);
                    Ret::default()
                });
                let queue = Rc::new(RefCell::new(results.to_vec()));
                let views: Views = Rc::default();
                let seen = Rc::clone(&views);
                logged(e, &calls, PROJECT, move |e, a| {
                    seen.borrow_mut().push((get(e, a[1]), get(e, a[2])));
                    let result = if queue.borrow().is_empty() {
                        [0.0; 4]
                    } else {
                        queue.borrow_mut().remove(0)
                    };
                    put(e, a[3], result);
                    Ret::default()
                });
                logged(e, &calls, SAMPLER, |e, a| {
                    put(e, a[0], [f32::from_bits(a[1]), 0.0, 0.0, 0.0]);
                    put(e, a[0] + 0x10, [0.0, 0.0, 0.0, 1.0]);
                    put(e, a[0] + 0x20, [1.0; 4]);
                    Ret::default()
                });
                let pairs: Pairs = Rc::default();
                let seen_pairs = Rc::clone(&pairs);
                logged(e, &calls, QUATERNION_PAIR_OP, move |e, a| {
                    seen_pairs.borrow_mut().push((get(e, a[1]), get(e, a[2])));
                    Ret::default()
                });
                for address in [STREAM_CONSTRUCT, STREAM_DESTRUCT] {
                    logged(e, &calls, address, |_, _| Ret::default());
                }
                for address in [STREAM_WRITE_STRING, STREAM_WRITE_FLOAT] {
                    logged(e, &calls, address, |_, a| Ret {
                        eax: a[0] + 1,
                        ..Ret::default()
                    });
                }
                let sink = e.mem.alloc(0x10);
                let sink_table = e.mem.alloc(0x20);
                e.mem.set_u32(sink, sink_table);
                e.mem.set_u32(sink_table + 0xc, SINK_FUNCTION);
                e.mem.set_u32(MESSAGE_SINK, sink);
                logged(e, &calls, SINK_FUNCTION, |_, _| Ret::default());

                let transforms = e.mem.alloc(0x30);
                put(e, transforms, [1.0, 2.0, 3.0, 0.0]);
                put(e, transforms + 0x10, [0.5; 4]);
                put(e, transforms + 0x20, [4.0, 5.0, 6.0, 0.0]);
                let options = e.mem.alloc(0x40);
                e.mem.set_u32(options, transforms);
                e.mem.set_u32(options + 4, count_4);
                e.mem.set_f32(options + 8, 3.0);
                e.mem.set_u32(options + 0xc, count_c);
                e.mem.set_u8(options + 0x13, flag);
                put(e, options + 0x20, [1.0, 0.0, 0.0, 0.0]);
                put(e, options + 0x30, [0.0, 1.0, 0.0, 0.0]);
                let this = e.mem.alloc(0x40);

                args![this, options].to_vec()
            })
            .goes_by_address(&[0x00e4_1220,0x00c8_5750,0x00c9_08c0,0x00e4_1bf0]).goes_by_address(&[0x00c7_4ac0])
            .run()
            .assert_same();
    }

    #[test]
    fn sample_transform_track() {
        Diff::new(entry!(
            0x00e4_1bf0,
            hkadefaultanimatedreferenceframe_reference_frame::sample_transform_track(
                Ptr, f32, Ptr, u32, f32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            for lane in 0..4u32 {
                let at = 4 * lane;
                let three = if lane < 3 { u32::MAX } else { 0 };
                e.mem.set_f32(ONES_INTERPOLATION + at, 1.0);
                e.mem.set_f32(ONES_VECTOR + at, 1.0);
                e.mem.set_f32(NEGATIVE_HALF_VECTOR + at, -0.5);
                e.mem.set_u32(SIGN_MASK + at, 0x8000_0000);
                e.mem.set_u32(CONJUGATE_MASK + at, three & 0x8000_0000);
                e.mem.set_u32(THREE_LANE_MASK + at, three);
            }
            e.mem.set_f32(FLOAT_ONE, 1.0);
            e.mem.set_f32(TWO_POW_32, 4_294_967_296.0);
            e.mem.set_f32(MISALIGNMENT_LIMIT, 0.01);
            e.mem.set_f64(ANGLE_UPPER_LIMIT, pi());
            e.mem.set_f64(ANGLE_PERIOD, tau());
            e.mem.set_f64(ANGLE_LOWER_LIMIT, -pi());
            let first_lane = 1.0f32;
            let calls: Calls = Rc::default();
            logged(e, &calls, QUATERNION_THUNK, |e, a| {
                let doubled = get(e, a[0]).map(|lane| lane * 2.0);
                put(e, a[0], doubled);
                Ret::default()
            });
            e.mem.set_f32(FIRST_LANE_BASE, first_lane);
            let track = track_of_three(e);
            let out = e.mem.alloc(0x30);

            args![
                out,
                0.25f32 + case.word(0) as f32 * 0.25,
                track,
                3u32,
                2.0f32
            ]
            .to_vec()
        })
        .goes_by_address(&[0x0056_11c0])
        .run()
        .assert_same();
    }
}
mod hkafootplacementiksolver_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_bounds::hkafootplacementiksolver_sdk;
    use engine_typed::havok::HAVOK;
    const VECTOR_GLOBAL: u32 = 0x0126_7e30;

    fn set_vector_global(e: &mut Engine) -> [u32; 4] {
        let words = [0x1111_1111, 0x2222_2222, 0x3333_3333, 0x4444_4444];
        for (lane, word) in words.iter().enumerate() {
            e.mem.set_u32(VECTOR_GLOBAL + 4 * lane as u32, *word);
        }
        words
    }

    #[test]
    fn the_first_constructor_is_reachable_through_the_uniform_form() {
        Diff::new(entry!(0x00cd_8820, hkafootplacementiksolver_sdk::the_first_constructor_is_reachable_through_the_uniform_form(Ptr, Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        set_vector_global(e);
        let source = e.mem.alloc(0x80);
        e.mem.set_f32(source,case.word(0) as f32);let this = e.mem.alloc(0x100);
args![this, source].to_vec()
}).run().assert_same();
    }
}
mod hkaabbutil_sweep {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_bounds::hkaabbutil_sweep;
    use engine_typed::havok::HAVOK;
    const BOUNDS_START_MAX: u32 = 0x0104_e148;

    const BOUNDS_START_MIN: u32 = 0x0104_da48;

    const KEEP_THREE_LANES: u32 = 0x010c_4c10;

    const HIGHEST: f32 = f32::MAX;

    fn out_block(e: &mut Engine) -> u32 {
        let at = e.mem.alloc(0x20);
        for word in 0..8u32 {
            e.mem.set_u32(at + 4 * word, 0xaaaa_aaaa);
        }
        at
    }

    fn points(e: &mut Engine, stride: u32, list: &[[f32; 3]]) -> u32 {
        let at = e.mem.alloc(stride * list.len() as u32 + 16);
        for (index, point) in list.iter().enumerate() {
            for (lane, value) in point.iter().enumerate() {
                e.mem
                    .set_f32(at + stride * index as u32 + 4 * lane as u32, *value);
            }
        }
        at
    }

    #[test]
    fn hk_aabb_util_calc_aabb() {
        Diff::new(entry!(
            0x00cb_eaf0,
            hkaabbutil_sweep::hk_aabb_util_calc_aabb(Ptr, i32, i32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(BOUNDS_START_MIN, HIGHEST);
            e.mem.set_f32(BOUNDS_START_MAX, -HIGHEST);
            for lane in 0..3u32 {
                e.mem.set_u32(KEEP_THREE_LANES + 4 * lane, 0xffff_ffff);
            }
            e.mem.set_u32(KEEP_THREE_LANES + 12, 0);

            let at = points(
                e,
                16,
                &[[1.0, 5.0, -2.0], [3.0, -1.0, 0.0], [-4.0, 2.0, 7.0]],
            );
            let out = out_block(e);
            args![
                Ptr::<()>::new(at),
                3 - case.word(0),
                16,
                Ptr::<()>::new(out)
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_aabb_util_calc_aabb_ov2() {
        Diff::new(entry!(
            0x00cb_eb70,
            hkaabbutil_sweep::hk_aabb_util_calc_aabb_ov2(Ptr, i32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(BOUNDS_START_MIN, HIGHEST);
            e.mem.set_f32(BOUNDS_START_MAX, -HIGHEST);
            for lane in 0..3u32 {
                e.mem.set_u32(KEEP_THREE_LANES + 4 * lane, 0xffff_ffff);
            }
            e.mem.set_u32(KEEP_THREE_LANES + 12, case.word(0));

            let out = out_block(e);
            args![Ptr::<()>::new(0), 0, Ptr::<()>::new(out)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bounds_of_pointed_to_vectors_for_no_vectors() {
        Diff::new(entry!(
            0x00cb_ebf0,
            hkaabbutil_sweep::bounds_of_pointed_to_vectors_for_no_vectors(Ptr, i32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f32(BOUNDS_START_MIN, HIGHEST);
            e.mem.set_f32(BOUNDS_START_MAX, -HIGHEST);
            for lane in 0..3u32 {
                e.mem.set_u32(KEEP_THREE_LANES + 4 * lane, 0xffff_ffff);
            }
            e.mem.set_u32(KEEP_THREE_LANES + 12, case.word(0));

            let out = out_block(e);
            args![Ptr::<()>::new(0), 0, Ptr::<()>::new(out)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkaanimationcontainerclass_sweep {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_bounds::hkaanimationcontainerclass_sweep;
    use std::rc::Rc;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const FREE_ARRAY: u32 = 0x00cc_0010;

    const FREE_BLOCK: u32 = 0x00cc_0008;

    type Log = crate::Observations<(u32, Vec<u32>)>;

    fn objects(e: &mut Engine, header: u32, held: &[u32], capacity: u32, owned: bool) -> u32 {
        let data = e.mem.alloc(capacity * 4);
        for (index, object) in held.iter().enumerate() {
            e.mem.set_u32(data + 4 * index as u32, *object);
        }
        e.mem.set_u32(header, data);
        e.mem.set_u32(header + 4, held.len() as u32);
        e.mem
            .set_u32(header + 8, capacity | if owned { 0 } else { 0x8000_0000 });
        data
    }

    #[test]
    fn container_destructor_releases_the_five_arrays_in_order() {
        Diff::new(entry!(0x00df_e720, hkaanimationcontainerclass_sweep::container_destructor_releases_the_five_arrays_in_order(Ptr))).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{

        let others: &[u32] = &[REMOVE_REFERENCE];

        e.map(0x0100_0000, 0x0030_0000);
        let log: Log = Rc::default();
        let vtable = e.mem.alloc(0x20);
        let alloc = e.mem.alloc(0x10);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(alloc, vtable);
        e.mem.set_u32(vtable + 8, FREE_BLOCK);
        e.mem.set_u32(vtable + 0x10, FREE_ARRAY);
        e.mem.set_u32(router + 0x10, alloc);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        for address in [FREE_BLOCK, FREE_ARRAY]
            .iter()
            .chain(others.iter())
            .copied()
        {
            let log = Rc::clone(&log);
            e.register_double(address, move |_, a| {
                log.borrow_mut().push((address, a.to_vec()));
                Ret::default()
            });
        }
        let ( _log, _alloc) = (log, alloc);
        let this = e.mem.alloc(0x50);
        let _skins = objects(e, this + 0x38, &[0x9001], 2, true);
        let _attachments = objects(e, this + 0x2c, &[], 2, true);
        let _bindings = objects(e, this + 0x20, &[0x7001, 0, 0x7002], 4, true);
        objects(e, this + 0x14, &[0x6001], 3, false);
        let _skeletons = objects(e, this + 0x8, &[0, 0x5001+case.word(0)], 5, true);
args![Ptr::<()>::new(this)].to_vec()
}).run().assert_same();
    }
}
mod hkafootplacementiksolver_sweep {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_bounds::hkafootplacementiksolver_sweep;
    use engine_typed::havok::HAVOK;
    const INPUT_DEFAULT_A: u32 = 0x0101_8238;

    const INPUT_DEFAULT_B: u32 = 0x0105_0de4;

    const INPUT_DEFAULT_C: u32 = 0x0101_2054;

    const INPUT_DEFAULT_D: u32 = 0x0101_6248;

    const INPUT_DEFAULT_E: u32 = 0x0103_0ff0;

    const VECTOR_GLOBAL: u32 = 0x0126_7e30;

    fn set_vector_global(e: &mut Engine) -> [u32; 4] {
        let words = [0x1111_1111, 0x2222_2222, 0x3333_3333, 0x4444_4444];
        for (lane, word) in words.iter().enumerate() {
            e.mem.set_u32(VECTOR_GLOBAL + 4 * lane as u32, *word);
        }
        words
    }

    #[test]
    fn the_second_constructor_sets_words_vectors_and_floats() {
        Diff::new(entry!(0x00cd_8920, hkafootplacementiksolver_sweep::the_second_constructor_sets_words_vectors_and_floats(Ptr) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);

        let _vector = set_vector_global(e);
        e.mem.set_u32(INPUT_DEFAULT_A, 0x3e80_0000);
        e.mem.set_u32(INPUT_DEFAULT_B, 0x7f80_0001);
        e.mem.set_u32(INPUT_DEFAULT_C, 0x4000_0000);
        e.mem.set_u32(INPUT_DEFAULT_D, 0xbf00_0000);
        e.mem.set_u32(INPUT_DEFAULT_E, 0x4120_0000+case.word(0));
        let this = e.mem.alloc(0x80);
        for offset in 0..0x80 {
            e.mem.set_u8(this + offset, 0xaa);
        }
args![Ptr::<()>::new(this)].to_vec()
}).run().assert_same();
    }
}
mod hkalookatiksolver_sweep {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::animation_and_bounds::hkalookatiksolver_sweep;
    use std::rc::Rc;
    const CRT_FIRST_TRIG: u32 = 0x00ec_9f70;

    const CRT_SECOND_TRIG: u32 = 0x00ec_a0a0;

    const LAST_LANE: u32 = 0x0101_1d78;

    const MINIMUM_LENGTH: u32 = 0x0103_2980;

    const PAIR_ANGLE: u32 = 0x00ce_00f0;

    const RATIO_ANGLE: u32 = 0x00ce_0c40;

    type Calls = crate::Observations<(u32, Vec<u32>)>;

    fn vector(e: &mut Engine, lanes: [f32; 4]) -> u32 {
        let at = e.mem.alloc(16);
        for (lane, value) in lanes.iter().enumerate() {
            e.mem.set_f32(at + 4 * lane as u32, *value);
        }
        at
    }

    #[test]
    fn spherical_to_cartesian_uses_the_helpers_in_the_exe_order() {
        Diff::new(entry!(
            0x00ce_0110,
            hkalookatiksolver_sweep::spherical_to_cartesian_uses_the_helpers_in_the_exe_order(Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f64(MINIMUM_LENGTH, f64::from(0.0001f32));
            let calls: Calls = Rc::default();
            for address in [CRT_FIRST_TRIG, CRT_SECOND_TRIG, RATIO_ANGLE, PAIR_ANGLE] {
                let calls = Rc::clone(&calls);
                e.register_double(address, move |_, a| {
                    calls.borrow_mut().push((address, a.to_vec()));
                    let wide = f64::from_bits(
                        u64::from(a[0]) | (u64::from(a.get(1).copied().unwrap_or(0)) << 32),
                    );
                    let first = f32::from_bits(a[0]);
                    let value = match address {
                        CRT_FIRST_TRIG => wide.cos(),
                        CRT_SECOND_TRIG => wide.sin(),
                        RATIO_ANGLE => f64::from(first * 2.0),
                        _ => f64::from(first - f32::from_bits(a[1])),
                    };
                    Ret {
                        st0: value,
                        ..Ret::default()
                    }
                });
            }

            let at = vector(e, [2.0 + case.word(0) as f32, 0.5, 0.25, 9.0]);
            e.mem.set_u32(LAST_LANE, 0x3f00_0000);
            args![Ptr::<()>::new(at)].to_vec()
        })
        .goes_by_address(&[0x00ec_9f70, 0x00ec_a0a0])
        .run()
        .assert_same();
    }

    #[test]
    fn cartesian_to_spherical_computes_length_and_angles() {
        Diff::new(entry!(
            0x00ce_01c0,
            hkalookatiksolver_sweep::cartesian_to_spherical_computes_length_and_angles(Ptr)
        ))
        .goes_by_address(&[0x00ce_0c40, 0x00ce_00f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.mem.set_f64(MINIMUM_LENGTH, f64::from(0.0001f32));
            let calls: Calls = Rc::default();
            for address in [CRT_FIRST_TRIG, CRT_SECOND_TRIG, RATIO_ANGLE, PAIR_ANGLE] {
                let calls = Rc::clone(&calls);
                e.register_double(address, move |_, a| {
                    calls.borrow_mut().push((address, a.to_vec()));
                    let wide = f64::from_bits(
                        u64::from(a[0]) | (u64::from(a.get(1).copied().unwrap_or(0)) << 32),
                    );
                    let first = f32::from_bits(a[0]);
                    let value = match address {
                        CRT_FIRST_TRIG => wide.cos(),
                        CRT_SECOND_TRIG => wide.sin(),
                        RATIO_ANGLE => f64::from(first * 2.0),
                        _ => f64::from(first - f32::from_bits(a[1])),
                    };
                    Ret {
                        st0: value,
                        ..Ret::default()
                    }
                });
            }

            let at = vector(e, [3.0 + case.word(0) as f32, 4.0, 12.0, 77.0]);
            e.mem.set_u32(LAST_LANE, 0x3f80_0000);
            args![Ptr::<()>::new(at)].to_vec()
        })
        .run()
        .assert_same();
    }
}
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
