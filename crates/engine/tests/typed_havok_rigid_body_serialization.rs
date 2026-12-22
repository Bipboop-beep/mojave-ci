//! Differential fixtures for Havok rigid body serialization.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
mod bhkragdollpenetrationutil_agent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::rigid_body_serialization::bhkragdollpenetrationutil_agent;
    use engine_typed::havok::rigid_body_serialization::BhkRagdollPenetrationUtil;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_GROW: u32 = 0x00c9_0940;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ERROR_OBJECT: u32 = 0x0126_8360;

    const HALF: u32 = 0x0101_6248;

    const IDENTITY_QUATERNION: u32 = 0x010c_71b0;

    const LANE_MASK_XYZ: u32 = 0x010c_4c10;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MINUS_HALF_VECTOR: u32 = 0x010c_71e0;

    const NO_NAME_TEXT: u32 = 0x010c_30bc;

    const NUB_SUFFIX: u32 = 0x010c_732c;

    const ONE: u32 = 0x0101_2068;

    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;

    const SET_FROM_TRANSFORM_NO_SCALE: u32 = 0x00ce_5070;

    const SIGN_MASK_ALL: u32 = 0x010c_44d0;

    const SIGN_MASK_XYZ: u32 = 0x010c_4c00;

    const STRCAT_S: u32 = 0x00ec_6bd2;

    const STRCPY_S: u32 = 0x00ec_65a6;

    const STREAM_CONSTRUCT: u32 = 0x00cb_1600;

    const STREAM_DESTRUCT: u32 = 0x00cc_00e0;

    const STREAM_WRITE: u32 = 0x00cc_01c0;

    const STRING_DUPLICATE: u32 = 0x00cb_1410;

    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;

    const STRING_PTR_ASSIGN_COPY: u32 = 0x00cb_0c30;

    const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;

    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;

    const STRNCPY_S: u32 = 0x00ec_8d5f;

    const THREE: u32 = 0x0101_7718;

    const TWO_DOUBLE: u32 = 0x0101_1590;

    const UNIT_SCALE_VECTOR: u32 = 0x010c_7170;

    type Vec4 = [f32; 4];

    const ZERO: u32 = 0x0101_1d78;

    fn load_vec(e: &Engine, address: u32) -> Vec4 {
        [
            e.mem.f32(address),
            e.mem.f32(address + 4),
            e.mem.f32(address + 8),
            e.mem.f32(address + 12),
        ]
    }

    fn store_vec(e: &mut Engine, address: u32, vector: Vec4) {
        for (lane, value) in vector.iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, *value);
        }
    }

    fn object_with_slots(e: &mut Engine, vtable: u32, slots: &[(u32, u32)]) -> u32 {
        let mut table = vec![0u32; 0x40];
        for (offset, target) in slots {
            table[(*offset / 4) as usize] = *target;
        }
        e.put_vtable(vtable, &table);
        let object = e.mem.alloc(0x400);
        e.mem.set_u32(object, vtable);
        object
    }

    fn skeleton_doubles(e: &mut Engine) -> crate::Observations<(u32, String)> {
        e.register(STRING_PTR_CONSTRUCT, |_, _| Ret::default());
        e.register(STRING_PTR_DESTRUCT, |_, _| Ret::default());
        e.register_double(SET_FROM_TRANSFORM_NO_SCALE, |e, a| {
            let translation = load_vec(e, a[1] + 0x30);
            store_vec(e, a[0], translation);
            store_vec(e, a[0] + 0x10, [0.0, 0.0, 0.0, 1.0]);
            store_vec(e, a[0] + 0x20, [1.0; 4]);
            Ret::default()
        });
        e.register_double(QUATERNION_SET_MUL, |e, a| {
            store_vec(e, a[0], [7.0, 7.0, 7.0, 7.0]);
            Ret::default()
        });
        e.register_double(STRING_DUPLICATE, |_, a| ret(a[0]));
        let assigned = Rc::new(RefCell::new(Vec::new()));
        let sink = assigned.clone();
        e.register_double(STRING_PTR_ASSIGN, move |e, a| {
            let text = if a[1] == 0 {
                String::new()
            } else {
                String::from_utf8(e.mem.cstr(a[1])).unwrap()
            };
            sink.borrow_mut().push((a[0], text));
            Ret::default()
        });
        e.register(STRING_PTR_ASSIGN_COPY, |_, _| Ret::default());
        e.register_double(STRCPY_S, |e, a| {
            let text = e.mem.cstr(a[2]);
            e.mem.set_cstr(a[0], &text);
            Ret::default()
        });
        e.register_double(STRNCPY_S, |e, a| {
            let text = e.mem.cstr(a[2]);
            e.mem.set_cstr(a[0], &text[..text.len().min(a[3] as usize)]);
            Ret::default()
        });
        e.register_double(STRCAT_S, |e, a| {
            let mut text = e.mem.cstr(a[0]);
            text.extend(e.mem.cstr(a[2]));
            e.mem.set_cstr(a[0], &text);
            Ret::default()
        });
        e.mem.set_cstr(NO_NAME_TEXT, b"No Name");
        e.mem.set_cstr(NUB_SUFFIX, b" Nub");
        assigned
    }

    fn skeleton_scene(e: &mut Engine, shape_kind: u32) -> SkeletonScene {
        install_heap(e);
        let rigid = [e.mem.alloc(0x240), e.mem.alloc(0x240)];
        let name = e.mem.alloc(16);
        e.mem.set_cstr(name, b"Bip01");
        e.mem.set_u32(rigid[0] + 0x74, name | 1);
        put_vec(e, rigid[0] + 0xf0 + 0x30, [1.0, 2.0, 3.0, 0.0]);
        put_vec(e, rigid[1] + 0xf0 + 0x30, [5.0, 5.0, 5.0, 0.0]);
        let bodies = e.mem.alloc(12);
        let data = e.mem.alloc(8);
        e.mem.set_u32(data, rigid[0]);
        e.mem.set_u32(data + 4, rigid[1]);
        e.mem.set_u32(bodies, data);
        e.mem.set_i32(bodies + 4, 2);

        let parents = e.mem.alloc(12);
        let parent_data = e.mem.alloc(4);
        let parent_entry = e.mem.alloc(0x20);
        e.mem.set_u32(parent_entry + 0x18, rigid[0]);
        e.mem.set_u32(parent_data, parent_entry);
        e.mem.set_u32(parents, parent_data);
        e.mem.set_i32(parents + 4, 1);

        let shape = e.mem.alloc(0x40);
        e.mem.set_u32(shape + 0xc, shape_kind);
        e.mem.set_f32(shape + 0x10, 1.5);
        put_vec(e, shape + 0x20, [0.0, 0.0, 0.0, 0.0]);
        put_vec(e, shape + 0x30, [0.0, 0.0, 2.0, 0.0]);
        e.mem.set_u32(rigid[1] + 0x10, shape);
        let record = e.mem.alloc(0x10);
        e.mem.set_u32(record + 8, rigid[1]);
        let record_data = e.mem.alloc(4);
        e.mem.set_u32(record_data, record);
        let extras = e.mem.alloc(0x10);
        e.mem.set_u32(extras + 4, record_data);
        e.mem.set_u32(extras + 8, 1);

        e.set_global(ZERO, 0.0f32);
        e.set_global(ONE, 1.0f32);
        e.set_global(HALF, 0.5f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(TWO_DOUBLE, 2.0f64);
        put_vec(e, MINUS_HALF_VECTOR, [-0.5; 4]);
        put_vec(e, UNIT_SCALE_VECTOR, [1.0; 4]);
        put_vec(e, IDENTITY_QUATERNION, [0.0, 0.0, 0.0, 1.0]);
        for lane in 0..4 {
            e.mem.set_u32(SIGN_MASK_ALL + 4 * lane, 0x8000_0000);
            e.mem.set_u32(
                SIGN_MASK_XYZ + 4 * lane,
                if lane < 3 { 0x8000_0000 } else { 0 },
            );
            e.mem.set_u32(
                LANE_MASK_XYZ + 4 * lane,
                if lane < 3 { 0xffff_ffff } else { 0 },
            );
        }
        SkeletonScene {
            bodies,
            parents,
            extras,
        }
    }

    struct SkeletonScene {
        bodies: u32,
        parents: u32,
        extras: u32,
    }

    fn install_heap(e: &mut Engine) {
        let allocator = object_with_slots(
            e,
            0x0200_0100,
            &[
                (4, 0x0900_0010),
                (8, 0x0900_0011),
                (0xc, 0x0900_0012),
                (0x10, 0x0900_0013),
            ],
        );
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
        e.register_double(0x0900_0010, |e, a| ret(e.mem.alloc(a[1])));
        e.register(0x0900_0011, |_, _| Ret::default());
        e.register_double(0x0900_0012, |e, a| {
            let requested = e.mem.u32(a[1]);
            ret(e.mem.alloc(requested))
        });
        e.register(0x0900_0013, |_, _| Ret::default());

        e.register_double(ARRAY_RESERVE, |e, a| {
            let buffer = e.mem.alloc(a[2] * a[3]);
            e.mem.set_u32(a[1], buffer);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        e.register_double(ARRAY_GROW, |e, a| {
            let size = e.mem.u32(a[1] + 4);
            let buffer = e.mem.alloc(16 * a[2].max(1));
            for item in 0..size {
                let value = e.mem.u32(e.mem.u32(a[1]) + 4 * item);
                e.mem.set_u32(buffer + 4 * item, value);
            }
            e.mem.set_u32(a[1], buffer);
            e.mem.set_u32(a[1] + 8, 4);
            Ret::default()
        });
    }

    fn put_vec(e: &mut Engine, address: u32, v: Vec4) {
        store_vec(e, address, v);
    }

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    #[test]
    fn bhk_ragdoll_penetration_util_create_skeleton_for_ragdoll() {
        Diff::new(entry!(0x00ca_21c0, bhkragdollpenetrationutil_agent::bhk_ragdoll_penetration_util_create_skeleton_for_ragdoll(Ptr, Ptr, Ptr, Ptr) -> Ptr)).goes_by_address(&[0x00c8_5750,0x00c9_08c0,0x00ce_5070,0x00cb_1410,0x00c6_6320,0x00cb_1600,0x00cc_01c0,0x00cc_00e0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let scene = skeleton_scene(e, 4-case.word(0));
        let _assigned = skeleton_doubles(e);

        let reporter = object_with_slots(e, 0x0300_9000, &[(0xc, 0x0900_0900)]);
        e.set_global(ERROR_OBJECT, reporter);
        e.register(0x0900_0900, |_, _| Ret::default());
        e.register(STREAM_CONSTRUCT, |_, _| Ret::default());
        e.register(STREAM_WRITE, |_, _| Ret::default());
        e.register(STREAM_DESTRUCT, |_, _| Ret::default());

        let util = e.new_object::<BhkRagdollPenetrationUtil>();
args![util, scene.bodies, scene.parents, scene.extras].to_vec()
}).goes_by_address(&[0x00cb_0a60, 0x00cb_0c10, 0x00ec_65a6, 0x00ec_6bd2, 0x00cb_0c30])
.run().assert_same();
    }
}
mod bhkragdollconstraint_conversion {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::rigid_body_serialization::bhkragdollconstraint_conversion;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const COUNT_RAGDOLL_CONSTRAINT: u32 = 0x0126_860c;

    type Log = crate::Observations<(u32, Vec<u32>)>;

    fn returning(e: &mut Engine, log: &Log, address: u32, value: u32) {
        let kept = Rc::clone(log);
        e.register_double(address, move |_, a| {
            kept.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
    }

    fn source_data(e: &mut Engine) -> u32 {
        let data = e.mem.alloc(0x140);
        for offset in (0x20..0xa0).step_by(4) {
            e.mem.set_f32(data + offset, 0.25 * offset as f32);
        }
        for (index, offset) in [0x11cu32, 0x12c, 0x130, 0x104, 0x108].iter().enumerate() {
            e.mem.set_f32(data + offset, 10.0 + index as f32);
        }
        e.mem.set_u32(data + 0xf8, 0x7f80_0001);
        e.mem.set_u8(data + 0xa2, 0x5a);
        data
    }

    const CLONE_LOCK: u32 = 0x00c8_76f0;

    const CLONE_UNLOCK: u32 = 0x00c8_7700;

    const CONSTRAINT_CLONE: u32 = 0x00c8_9730;

    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;

    const BASE_REF_CONSTRUCT: u32 = 0x00a5_d3a0;

    const SCOPE_WORD: u32 = 0x2b4;

    const CINFO_SAVE_BINARY: u32 = 0x00c8_a280;

    const CINFO_SAVE_MOTOR: u32 = 0x00c8_a4b0;

    const WRITE_DOUBLE: u32 = 0x0900_0020;

    fn stream_owner(e: &mut Engine, version: u32) -> (u32, u32) {
        let stream = e.mem.alloc(0x10);
        e.mem.set_u32(stream + 8, READ_DOUBLE);
        e.mem.set_u32(stream + 0xc, WRITE_DOUBLE);
        let owner = e.mem.alloc(0x260);
        e.mem.set_u32(owner + 4, version);
        e.mem.set_u32(owner + 0x24c, stream);
        e.mem.set_u32(owner + 0x250, stream);
        (owner, stream)
    }

    const READ_DOUBLE: u32 = 0x0900_0010;

    const CINFO_GET_VIEWER_STRINGS: u32 = 0x00c8_a560;

    const COPY_POINT: u32 = 0x004a_3970;

    const DEGREES_PER_RADIAN: u32 = 0x0102_f248;

    const NI_GET_VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;

    const NI_POINT3_GET_VIEWER_STRING: u32 = 0x00a5_9af0;

    const STRINGS_GROW: u32 = 0x0096_ad30;

    const STRINGS_SET_AT: u32 = 0x0096_ae90;

    fn viewer_array(e: &mut Engine, log: &Log, capacity: u16) -> u32 {
        let array = e.mem.alloc(0x10);
        let table = e.mem.alloc(0x100);
        e.mem.set_u32(array + 4, table);
        e.mem.set_u16(array + 8, capacity);
        e.mem.set_u16(array + 0xe, 4);
        let kept = Rc::clone(log);
        e.register_double(STRINGS_GROW, move |e, a| {
            kept.borrow_mut().push((STRINGS_GROW, a.to_vec()));
            e.mem.set_u16(a[0] + 8, a[1] as u16);
            Ret::default()
        });
        e.register_double(STRINGS_SET_AT, move |e, a| {
            let table = e.mem.u32(a[0] + 4);
            let value = e.mem.u32(a[2]);
            e.mem.set_u32(table + 4 * a[1], value);
            e.mem.set_u16(a[0] + 0xa, a[1] as u16 + 1);
            Ret::default()
        });
        array
    }

    #[test]
    fn bhk_ragdoll_constraint_create_clone() {
        Diff::new(
            entry!(0x00cc_69d0, bhkragdollconstraint_conversion::bhk_ragdoll_constraint_create_clone(Ptr, u32) -> Ptr),
        )

            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let quiet: &[u32] = &[
                    CLONE_LOCK,
                    CLONE_UNLOCK,
                    BASE_REF_CONSTRUCT,
                    CONSTRAINT_CLONE,
                ];
                e.map(0x0100_0000, 0x0030_0000);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                for &address in quiet {
                    returning(e, &log, address, 0);
                }
                let _log = log;
                let block = e.mem.alloc(0x10);
                e.register_double(HEAP_ALLOCATE, move |e, _| {
                    let _word = e.tls() + SCOPE_WORD;
                    Ret {
                        eax: block,
                        ..Ret::default()
                    }
                });
                e.set_global(COUNT_RAGDOLL_CONSTRAINT, 0u32);
                let word = e.tls() + SCOPE_WORD;
                e.mem.set_u32(word, 0x77);
                let this = e.mem.alloc(0x10);
                args![this, 0x55u32+case.word(0)].to_vec()
            })
            .goes_by_address(&[0x00c8_76f0,0x00c8_7c30,0x00c8_7700]).goes_by_address(&[0x00aa_13e0, 0x00c8_9730])
            .run()
            .assert_same();
    }

    #[test]
    fn hk_ragdoll_constraint_cinfo_save_binary() {
        Diff::new(entry!(
            0x00cc_6ef0,
            bhkragdollconstraint_conversion::hk_ragdoll_constraint_cinfo_save_binary(Ptr, Ptr)
        ))
        .family_with_doubles(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let quiet: &[u32] = &[CINFO_SAVE_BINARY, CINFO_SAVE_MOTOR];
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            for &address in quiet {
                returning(e, &log, address, 0);
            }
            let _log = log;
            let written: crate::Observations<(u32, Vec<u8>)> = Rc::new(RefCell::new(Vec::new()));
            let kept = Rc::clone(&written);
            e.register_double(WRITE_DOUBLE, move |e, a| {
                kept.borrow_mut().push((a[1], e.mem.bytes(a[1], a[2])));
                Ret {
                    eax: a[2],
                    ..Ret::default()
                }
            });
            let (writer, _stream) = stream_owner(e, 0);
            let data = source_data(e);
            e.mem.set_u32(data + 0xe0, 0x7000 + case.word(0));
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this + 4, data);
            args![this, writer].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_ragdoll_constraint_cinfo_get_viewer_strings() {
        Diff::new(entry!(
            0x00cc_7090,
            bhkragdollconstraint_conversion::hk_ragdoll_constraint_cinfo_get_viewer_strings(
                Ptr, u32
            )
        ))
        .family_with_doubles(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let quiet: &[u32] = &[CINFO_GET_VIEWER_STRINGS, COPY_POINT];
            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            for &address in quiet {
                returning(e, &log, address, 0);
            }

            let next = Rc::new(RefCell::new(0x100u32));
            for address in [NI_POINT3_GET_VIEWER_STRING, NI_GET_VIEWER_STRING_FLOAT] {
                let kept = Rc::clone(&log);
                let next = Rc::clone(&next);
                e.register_double(address, move |_, a| {
                    kept.borrow_mut().push((address, a.to_vec()));
                    *next.borrow_mut() += 1;
                    Ret {
                        eax: *next.borrow() - 1,
                        ..Ret::default()
                    }
                });
            }
            e.set_global(DEGREES_PER_RADIAN, 57.295_776_f64);
            let array = viewer_array(e, &log, 4);
            let data = e.mem.alloc(0x140);
            for (index, offset) in [0x11cu32, 0x12c, 0x130, 0x104, 0x108].iter().enumerate() {
                e.mem
                    .set_f32(data + offset, 0.5 + case.word(0) as f32 + index as f32);
            }
            e.mem.set_u32(data + 0xf8, 0x7f80_0001);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this + 4, data);
            args![this, array].to_vec()
        })
        .goes_by_address(&[0x004a_3970, 0x00a5_9af0, 0x0096_ae90])
        .goes_by_address(&[0x0096_ad30])
        .run()
        .assert_same();
    }
}
mod bhkragdollconstraint_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::rigid_body_serialization::bhkragdollconstraint_dispatch;
    use engine_typed::havok::HAVOK;

    #[test]
    fn hk_hinge_constraint_cinfo_apply_scale() {
        Diff::new(entry!(
            0x00cb_d9e0,
            bhkragdollconstraint_dispatch::hk_hinge_constraint_cinfo_apply_scale(f32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let data = e.mem.alloc(0xa0);
            for lane in 0..4 {
                e.mem.set_f32(data + 0x50 + 4 * lane, 1.0 + lane as f32);
                e.mem.set_f32(data + 0x90 + 4 * lane, -2.0);
                e.mem.set_f32(data + 0x20 + 4 * lane, 7.0);
            }
            args![1.0f32 + case.word(0) as f32, data].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkragdollpenetrationutil_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::rigid_body_serialization::bhkragdollpenetrationutil_dispatch;
    use engine_typed::havok::HAVOK;
    const SYSTEM_ARRAY_VTABLE: u32 = 0x010c_7310;

    const BODY_LIST_TYPE: u32 = 0x0120_43f8;

    const DYNAMIC_CAST: u32 = 0x0065_3290;

    const SIMPLE_ARRAY_RESIZE: u32 = 0x0042_fc00;

    fn collectable_node(
        e: &mut Engine,
        base: u32,
        first_kinds: &[u32],
        second_kinds: &[u32],
    ) -> (u32, u32) {
        let owner = e.mem.alloc(0x20);
        let casted = e.mem.alloc(0x20);
        let holder = e.mem.alloc(0x20);
        let bodies = body_list(e, base, first_kinds, second_kinds);
        e.mem.set_u32(casted + 0x10, holder);
        e.mem.set_u32(holder + 8, bodies);
        let node = object_with_slots(e, base + 0x8000, &[(0xc, 0x0900_0100)]);
        e.mem.set_u32(node + 0x1c, owner);
        e.register(0x0900_0100, |_, _| ret(0));
        e.register_double(DYNAMIC_CAST, move |_, a| {
            assert_eq!(a[1], BODY_LIST_TYPE);
            ret(if a[0] == owner { casted } else { 0 })
        });
        (node, owner)
    }

    fn growing_list(e: &mut Engine, vtable: u32) -> u32 {
        e.register_double(0x0900_0200, |e, a| ret(e.mem.alloc(a[1] * 4)));
        e.register_double(0x0900_0201, |e, a| {
            let old_size = e.mem.u32(a[0] + 8);
            let buffer = e.mem.alloc(a[2] * 4);
            for item in 0..old_size {
                let value = e.mem.u32(a[1] + 4 * item);
                e.mem.set_u32(buffer + 4 * item, value);
            }
            ret(buffer)
        });
        object_with_slots(e, vtable, &[(4, 0x0900_0200), (0xc, 0x0900_0201)])
    }

    fn object_with_slots(e: &mut Engine, vtable: u32, slots: &[(u32, u32)]) -> u32 {
        let mut table = vec![0u32; 0x40];
        for (offset, target) in slots {
            table[(*offset / 4) as usize] = *target;
        }
        e.put_vtable(vtable, &table);
        let object = e.mem.alloc(0x400);
        e.mem.set_u32(object, vtable);
        object
    }

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    fn body_list(e: &mut Engine, base: u32, first_kinds: &[u32], second_kinds: &[u32]) -> u32 {
        let list = e.mem.alloc(0x100);
        let first = e.mem.alloc(0x30 * first_kinds.len().max(1) as u32);
        for (i, kind) in first_kinds.iter().enumerate() {
            let object = kind_object(e, base + 0x100 * i as u32, *kind);
            let item = e.mem.alloc(0x20);
            e.mem.set_u32(item + 0xc, object);
            e.mem.set_u32(first + 0x30 * i as u32, item);
        }
        e.mem.set_u16(list + 0xb0, first_kinds.len() as u16);
        e.mem.set_u32(list + 0xac, first);
        let second = e.mem.alloc(4 * second_kinds.len().max(1) as u32);
        for (i, kind) in second_kinds.iter().enumerate() {
            let object = kind_object(e, base + 0x1000 + 0x100 * i as u32, *kind);
            let item = e.mem.alloc(0x20);
            e.mem.set_u32(item + 0xc, object);
            e.mem.set_u32(second + 4 * i as u32, item);
        }
        e.mem.set_i32(list + 0xb8, second_kinds.len() as i32);
        e.mem.set_u32(list + 0xb4, second);
        list
    }

    fn kind_object(e: &mut Engine, vtable: u32, kind: u32) -> u32 {
        let target = 0x0a00_0000 + (vtable >> 8);
        e.register_double(target, move |_, _| ret(kind));
        object_with_slots(e, vtable, &[(0x20, target)])
    }

    const ARRAY_GROW: u32 = 0x00c9_0940;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const GET_PROPERTY: u32 = 0x00c8_5ef0;

    const LISTED_ITEM_RTTI: u32 = 0x0126_818c;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const PROPERTY_CAST_TYPE: u32 = 0x0126_817c;

    fn gather_scene(e: &mut Engine, property: u32, owner_kinds: &[u32]) -> Gather {
        install_heap(e);
        let hk_object = e.mem.alloc(0x20);
        let body = e.mem.alloc(0x40);
        e.mem.set_u32(body + 8, hk_object);
        let mut next = 0;
        let mut head = 0;
        for (i, kind) in owner_kinds.iter().enumerate().rev() {
            let owner = kind_object(e, 0x0300_0000 + 0x100 * i as u32, *kind);
            let wrapped = e.mem.alloc(0x20);
            e.mem.set_u32(wrapped + 0xc, owner);
            let item = object_with_slots(e, 0x0301_0000 + 0x100 * i as u32, &[(8, 0x0900_0500)]);
            e.mem.set_u32(item + 8, wrapped);
            if i == 0 {
                head = item;
            } else {
                let node = e.mem.alloc(8);
                e.mem.set_u32(node, item);
                e.mem.set_u32(node + 4, next);
                next = node;
            }
        }
        e.mem.set_u32(body + 0x14, head);
        e.mem.set_u32(body + 0x18, next);
        e.register_double(0x0900_0500, |_, _| ret(LISTED_ITEM_RTTI));
        e.register_double(GET_PROPERTY, move |e, a| {
            e.mem.set_u32(a[0], property);
            e.mem.set_u32(a[0] + 4, 0);
            ret(a[0])
        });
        e.register_double(DYNAMIC_CAST, |_, a| {
            assert_eq!(a[1], PROPERTY_CAST_TYPE);
            ret(a[0])
        });
        let list_a = e.mem.alloc(12);
        let list_b = e.mem.alloc(12);
        e.mem.set_u32(list_a + 8, 0x8000_0000);
        e.mem.set_u32(list_b + 8, 0x8000_0000);
        Gather {
            body,
            list_a,
            list_b,
        }
    }

    struct Gather {
        body: u32,
        list_a: u32,
        list_b: u32,
    }

    fn install_heap(e: &mut Engine) {
        let allocator = object_with_slots(
            e,
            0x0200_0100,
            &[
                (4, 0x0900_0010),
                (8, 0x0900_0011),
                (0xc, 0x0900_0012),
                (0x10, 0x0900_0013),
            ],
        );
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
        e.register_double(0x0900_0010, |e, a| ret(e.mem.alloc(a[1])));
        e.register(0x0900_0011, |_, _| Ret::default());
        e.register_double(0x0900_0012, |e, a| {
            let requested = e.mem.u32(a[1]);
            ret(e.mem.alloc(requested))
        });
        e.register(0x0900_0013, |_, _| Ret::default());

        e.register_double(ARRAY_RESERVE, |e, a| {
            let buffer = e.mem.alloc(a[2] * a[3]);
            e.mem.set_u32(a[1], buffer);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        e.register_double(ARRAY_GROW, |e, a| {
            let size = e.mem.u32(a[1] + 4);
            let buffer = e.mem.alloc(16 * a[2].max(1));
            for item in 0..size {
                let value = e.mem.u32(e.mem.u32(a[1]) + 4 * item);
                e.mem.set_u32(buffer + 4 * item, value);
            }
            e.mem.set_u32(a[1], buffer);
            e.mem.set_u32(a[1] + 8, 4);
            Ret::default()
        });
    }

    const OUTPUT_ELEMENT_DESTRUCT: u32 = 0x00d1_fa10;

    #[test]
    fn the_array_destructor_frees_the_buffer_through_the_static_slot() {
        Diff::new(entry!(0x00ca_0d40, bhkragdollpenetrationutil_dispatch::the_array_destructor_frees_the_buffer_through_the_static_slot(Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let array = e.mem.alloc(0x10);
                let buffer = e.mem.alloc(0x10);
                e.mem.set_u32(array + 4, buffer);
                e.mem.set_u32(array + 8, 3-case.word(0));
                e.mem.set_u32(array + 0xc, 4);
                e.mem.set_u32(SYSTEM_ARRAY_VTABLE + 8, 0x0900_0001);
                e.register(0x0900_0001, |_, _| Ret::default());

                args![array].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn collecting_visits_the_children_and_grows_a_full_list() {
        Diff::new(entry!(0x00ca_0f00, bhkragdollpenetrationutil_dispatch::collecting_visits_the_children_and_grows_a_full_list(Ptr, u32, u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).goes_by_address(&[0x0065_3290, 0x0042_fc00])
.setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let (node, _) = collectable_node(e, 0x0300_0000, &[0xb], &[7]);
                let child = object_with_slots(e, 0x0310_0000, &[(0xc, 0x0900_0101)]);
                e.register(0x0900_0101, |_, _| ret(0));
                let children = e.mem.alloc(4);
                e.mem.set_u32(children, child);
                let as_node = e.mem.alloc(0x100);
                e.mem.set_u16(as_node + 0xa6, 1);
                e.mem.set_u32(as_node + 0xa0, children);
                e.register_double(0x0900_0100, move |_, _| ret(as_node));
                let list = growing_list(e, 0x0300_f000);

                let data = e.mem.alloc(16);
                for i in 0..4 {
                    e.mem.set_u32(data + 4 * i, 0x100 + i);
                }
                e.mem.set_u32(list + 4, data);
                e.mem.set_u32(list + 8, 4);
                e.mem.set_u32(list + 0xc, 4);
                e.register_double(SIMPLE_ARRAY_RESIZE, |e, a| {
                    let buffer = e.mem.alloc(a[1] * 4);
                    for i in 0..a[2] {
                        let value = e.mem.u32(e.mem.u32(a[0] + 4) + 4 * i);
                        e.mem.set_u32(buffer + 4 * i, value);
                    }
                    e.mem.set_u32(a[0] + 4, buffer);
                    Ret::default()
                });

                args![0x1234u32+case.word(0), node, list].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn gathering_collects_the_items_and_the_body() {
        Diff::new(entry!(
            0x00ca_11e0,
            bhkragdollpenetrationutil_dispatch::gathering_collects_the_items_and_the_body(
                Ptr, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00c8_5ef0, 0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let scene = gather_scene(e, 0, &[3, 4 + case.word(0)]);

            args![0x1234u32, scene.body, scene.list_a, scene.list_b].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn emptying_the_penetration_array_destroys_items_and_frees_owned_buffers() {
        Diff::new(entry!(0x00ca_1fb0, bhkragdollpenetrationutil_dispatch::emptying_the_penetration_array_destroys_items_and_frees_owned_buffers(Ptr)))

            .goes_by_address(&[0x00c8_5750,0x00d1_fa10]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                install_heap(e);
                e.register(OUTPUT_ELEMENT_DESTRUCT, |_, _| Ret::default());
                let array = e.mem.alloc(12);
                let data = e.mem.alloc(0x60);
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 4, 2);
                e.mem.set_u32(array + 8, 2-case.word(0));

                args![array].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod bhkrigidbodyt_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::rigid_body_serialization::bhkrigidbodyt_dispatch;
    const RIGID_BODY_COPY_MEMBERS: u32 = 0x00c8_f2a0;

    type Vector = [f32; 4];

    fn store_vector(e: &mut Engine, address: u32, vector: Vector) {
        for (lane, value) in vector.into_iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, value);
        }
    }

    const CREATE_CINFO_SLOT: u32 = 0x7fff_00b4;

    fn body_t(e: &mut Engine, slots: &[(u32, u32)], rotation: Vector, offset: Vector) -> u32 {
        let table = vtable_with(e, slots);
        let this = object_with(e, table);
        let havok = e.mem.alloc(0x200);
        e.mem.set_u32(this + 8, havok);
        store_vector(e, this + 0x20, rotation);
        store_vector(e, this + 0x30, offset);
        this
    }

    fn object_with(e: &mut Engine, table: u32) -> u32 {
        let object = e.mem.alloc(0x100);
        e.mem.set_u32(object, table);
        object
    }

    fn vtable_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (offset, target) in slots {
            e.mem.set_u32(table + offset, *target);
        }
        table
    }

    #[test]
    fn bhk_rigid_body_t_copy_members() {
        Diff::new(entry!(
            0x00cb_30d0,
            bhkrigidbodyt_dispatch::bhk_rigid_body_t_copy_members(Ptr, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(RIGID_BODY_COPY_MEMBERS, |_, _| Ret::default());
            let cinfo = e.mem.alloc(0x60);
            e.register_double(CREATE_CINFO_SLOT, move |_, _| cinfo.into_ret());
            let this = body_t(
                e,
                &[(0xb4, CREATE_CINFO_SLOT)],
                [1.0, 2.0, 3.0, 4.0],
                [5.0, 6.0, 7.0, 8.0],
            );
            let process = e.mem.alloc(0x20);
            e.mem.set_f32(process + 0x10, 1.0);
            args![this, 0x7000u32 + case.word(0), process].to_vec()
        })
        .goes_by_address(&[0x00c8_f2a0])
        .run()
        .assert_same();
    }
}
mod bhkserializable_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::rigid_body_serialization::bhkserializable_dispatch;
    use engine_typed::havok::HAVOK;
    fn object(e: &mut Engine) -> u32 {
        e.put_vtable(
            OBJECT_VTABLE,
            &(0..0x30)
                .map(|slot| match slot * 4 {
                    0x8c => SET_HK_OBJECT_SLOT,
                    0x94 => GET_WORLD_SLOT,
                    0xa0 => REMOVE_SLOT,
                    0xa4 => POST_INIT_SLOT,
                    0xa8 => CINFO_SIZE_SLOT,
                    0xac => LOAD_CINFO_SLOT,
                    0xb0 => SET_CINFO_SLOT,
                    0xb4 => CREATE_CINFO_SLOT,
                    _ => 0,
                })
                .collect::<Vec<u32>>(),
        );
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, OBJECT_VTABLE);
        this
    }

    fn virtual_doubles(e: &mut Engine, cinfo: u32, size: u32) {
        e.register_double(CREATE_CINFO_SLOT, move |e, a| {
            e.mem.set_u8(a[1], 1);
            cinfo.into_ret()
        });
        e.register_double(CINFO_SIZE_SLOT, move |_, _| size.into_ret());
        for slot in [
            SET_HK_OBJECT_SLOT,
            REMOVE_SLOT,
            POST_INIT_SLOT,
            LOAD_CINFO_SLOT,
            SET_CINFO_SLOT,
        ] {
            e.register(slot, |_, _| Ret::default());
        }
    }

    const CINFO_SIZE_SLOT: u32 = 0x7000_00a8;

    const CREATE_CINFO_SLOT: u32 = 0x7000_00b4;

    const GET_WORLD_SLOT: u32 = 0x7000_0094;

    const LOAD_CINFO_SLOT: u32 = 0x7000_00ac;

    const OBJECT_VTABLE: u32 = 0x7001_1000;

    const POST_INIT_SLOT: u32 = 0x7000_00a4;

    const REMOVE_SLOT: u32 = 0x7000_00a0;

    const SET_CINFO_SLOT: u32 = 0x7000_00b0;

    const SET_HK_OBJECT_SLOT: u32 = 0x7000_008c;

    const READ_FILE: u32 = 0x7000_1000;

    #[test]
    fn bhk_serializable_load_c_info() {
        Diff::new(entry!(0x00c8_7710, bhkserializable_dispatch::bhk_serializable_load_c_info(Ptr, Ptr) -> u32))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);

                virtual_doubles(e, 0x5000, 0x30);
                e.register(READ_FILE, |_, _| 0x28u32.into_ret());
                let this = object(e);
                let file = e.mem.alloc(0x10);
                e.mem.set_u32(file + 4, 100+case.word(0));
                e.mem.set_u32(file + 8, READ_FILE);
                let stream = e.mem.alloc(0x260);
                e.mem.set_u32(stream + 0x24c, file);
                args![this, stream].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod bhkprismaticconstraint_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::rigid_body_serialization::bhkprismaticconstraint_group;
    use engine_typed::havok::rigid_body_serialization::PrismaticCinfo;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const BASE_COUNT: u32 = 0x0126_8188;

    const CINFO_SAVE_BINARY: u32 = 0x00c8_a280;

    const CINFO_WRITE_MOTOR: u32 = 0x00c8_a4b0;

    const OBJECT_COUNT: u32 = 0x0126_8618;

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    fn stream_fixture(e: &mut Engine, version: u32, read: u32, write: u32) -> (u32, u32) {
        let stream = e.mem.alloc(0x260);
        let io = e.mem.alloc(0x20);
        e.mem.set_u32(stream + 4, version);
        e.mem.set_u32(stream + 0x24c, io);
        e.mem.set_u32(stream + 0x250, io);
        e.mem.set_u32(io + 4, 10);
        e.mem.set_u32(io + 8, read);
        e.mem.set_u32(io + 0xc, write);
        (stream, io)
    }

    #[test]
    fn bhk_prismatic_constraint_save_binary() {
        Diff::new(entry!(
            0x00cc_7bc0,
            bhkprismaticconstraint_group::bhk_prismatic_constraint_save_binary(
                Ptr<PrismaticCinfo>,
                Ptr,
            )
        ))
        .family_with_doubles(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let motor = [0u32, 0x9999][case.word(0) as usize];

            e.map(BASE_COUNT, 4);
            e.map(OBJECT_COUNT, 4);

            e.register(CINFO_SAVE_BINARY, |_, _| Ret::default());
            e.register(CINFO_WRITE_MOTOR, |_, _| Ret::default());
            let data = e.mem.alloc(0xd0);
            e.mem.set_u32(data + 0xac, motor);
            let this = e.new_object::<PrismaticCinfo>();
            e.set(this, PrismaticCinfo::data, Ptr::new(data));
            let sizes = Rc::new(RefCell::new(Vec::new()));
            let seen = sizes.clone();
            e.register_double(0x7000_000c, move |e, a| {
                seen.borrow_mut().push(e.mem.u32(a[3]));
                ret(a[2])
            });
            let (stream, _io) = stream_fixture(e, 0x20, 0x7000_0008, 0x7000_000c);
            args![this, stream].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkragdolllimitsconstraint_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::rigid_body_serialization::bhkragdolllimitsconstraint_group;
    const CONSTRAINT_CINFO_LOAD_BINARY: u32 = 0x00c8_a230;

    const SWAP_BLOCK: u32 = 0x00c8_cdb0;

    fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }

    fn stream_setup(e: &mut Engine) -> (u32, u32, u32, u32) {
        let (this, data) = wrapper_with_data(e);
        let file = object(e, &[]);
        e.mem.set_u32(file + 8, 0x0900_0040);
        e.mem.set_u32(file + 0xc, 0x0900_0044);
        e.mem.set_u32(file + 4, 100);
        let stream = e.mem.alloc(0x300);
        e.mem.set_u32(stream + 0x24c, file);
        e.mem.set_u32(stream + 0x250, file);
        (this, data, stream, file)
    }

    fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (offset, target) in slots {
            e.mem.set_u32(table + offset, *target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, table);
        object
    }

    fn wrapper_with_data(e: &mut Engine) -> (u32, u32) {
        let this = e.mem.alloc(0x20);
        let data = e.mem.alloc(0xd0);
        e.mem.set_u32(this + 4, data);
        for word in 0..24u32 {
            e.mem.set_u32(data + 0x20 + 4 * word, 0x100 + word);
        }
        for (offset, value) in [
            (0xa0u32, 1.0f32),
            (0xb0, 2.0),
            (0xb4, 3.0),
            (0x88, 4.0),
            (0x8c, 5.0),
        ] {
            e.mem.set_f32(data + offset, value);
        }
        (this, data)
    }

    const CONSTRAINT_CINFO_SAVE_BINARY: u32 = 0x00c8_a280;

    #[test]
    fn hk_ragdoll_limits_constraint_cinfo_load_binary() {
        Diff::new(entry!(
            0x00cc_61f0,
            bhkragdolllimitsconstraint_group::hk_ragdoll_limits_constraint_cinfo_load_binary(
                Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00c8_cdb0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let flag = [0u8, 1][case.word(0) as usize];

            let (this, _data, stream, _file) = stream_setup(e);
            e.mem.set_u8(stream + 0x1e5, flag);
            e.register(CONSTRAINT_CINFO_LOAD_BINARY, nothing);
            e.register(SWAP_BLOCK, nothing);
            e.register(0x0900_0040, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });

            args![this, stream].to_vec()
        })
        .goes_by_address(&[0x00c8_a230])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_ragdoll_limits_constraint_cinfo_save_binary() {
        Diff::new(entry!(
            0x00cc_63e0,
            bhkragdolllimitsconstraint_group::hk_ragdoll_limits_constraint_cinfo_save_binary(
                Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00c8_cdb0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let flag = [0u8, 1][case.word(0) as usize];

            let (this, _data, stream, _file) = stream_setup(e);
            e.mem.set_u8(stream + 0x1e4, flag);
            e.register(CONSTRAINT_CINFO_SAVE_BINARY, nothing);
            e.register(SWAP_BLOCK, nothing);
            e.register(0x0900_0044, |_, a| Ret {
                eax: a[2],
                ..Ret::default()
            });

            args![this, stream].to_vec()
        })
        .goes_by_address(&[0x00c8_a280])
        .run()
        .assert_same();
    }
}
mod bhkragdollconstraint_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::rigid_body_serialization::bhkragdollconstraint_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CINFO_LOAD_BINARY: u32 = 0x00c8_a230;

    const CINFO_LOAD_MOTOR: u32 = 0x00c8_a330;

    const DATA_SET_MOTOR_0: u32 = 0x00cd_ea70;

    const DATA_SET_MOTOR_1: u32 = 0x00cd_eab0;

    const DATA_SET_MOTOR_2: u32 = 0x00cd_ea90;

    const DEFAULT_FRICTION_TORQUE: u32 = 0x0101_6410;

    const HALF: u32 = 0x0101_6248;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const THREE: u32 = 0x0101_7718;

    const ZERO: u32 = 0x0101_1d78;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn float_bytes(values: &[f32]) -> Vec<u8> {
        values.iter().flat_map(|v| v.to_le_bytes()).collect()
    }

    fn install_reader(e: &mut Engine, input: Vec<u8>) {
        let input = RefCell::new(std::collections::VecDeque::from(input));
        e.register_double(READ_DOUBLE, move |e, a| {
            assert_eq!(e.mem.u32(a[3]), a[2]);
            assert_eq!(a[4], 1);
            for offset in 0..a[2] {
                let byte = input.borrow_mut().pop_front().unwrap();
                e.mem.set_u8(a[1] + offset, byte);
            }
            Ret {
                eax: a[2],
                ..Ret::default()
            }
        });
    }

    fn returning(e: &mut Engine, log: &Log, address: u32, value: u32) {
        let kept = Rc::clone(log);
        e.register_double(address, move |_, a| {
            kept.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
    }

    fn set_normalise_constants(e: &mut Engine) {
        e.set_global(ZERO, 0.0f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(HALF, 0.5f32);
        e.set_global(DEFAULT_FRICTION_TORQUE, 100.0f32);
    }

    fn stream_owner(e: &mut Engine, version: u32) -> (u32, u32) {
        let stream = e.mem.alloc(0x10);
        e.mem.set_u32(stream + 8, READ_DOUBLE);
        e.mem.set_u32(stream + 0xc, WRITE_DOUBLE);
        let owner = e.mem.alloc(0x260);
        e.mem.set_u32(owner + 4, version);
        e.mem.set_u32(owner + 0x24c, stream);
        e.mem.set_u32(owner + 0x250, stream);
        (owner, stream)
    }

    const READ_DOUBLE: u32 = 0x0900_0010;

    const WRITE_DOUBLE: u32 = 0x0900_0020;

    #[test]
    fn hk_ragdoll_constraint_cinfo_load_binary() {
        Diff::new(entry!(
            0x00cc_6b80,
            bhkragdollconstraint_link::hk_ragdoll_constraint_cinfo_load_binary(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let quiet: &[u32] = &[CINFO_LOAD_BINARY];

            e.map(0x0100_0000, 0x0030_0000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            for &address in quiet {
                returning(e, &log, address, 0);
            }

            for address in [
                DATA_SET_MOTOR_0,
                DATA_SET_MOTOR_1,
                DATA_SET_MOTOR_2,
                REMOVE_REFERENCE,
            ] {
                returning(e, &log, address, 0);
            }
            returning(e, &log, CINFO_LOAD_MOTOR, 0x7000);
            set_normalise_constants(e);
            let mut first = vec![0.0f32; 16];
            first[0] = 2.0; // twist axis A (0x20): length 2
            first[4 + 1] = 4.0; // plane axis A (0x30): length 4
            first[4 + 3] = 8.0; // its w lane is scaled too
            let mut second = vec![0.0f32; 16];
            second[0] = 3.0; // twist axis B (0x60)
            second[4 + 3] = 5.0; // plane axis B (0x70): zero length, so everything becomes 0
            let mut input = float_bytes(&first);
            input.extend(float_bytes(&second));
            input.extend(float_bytes(&[1.0, 2.0, 3.0, 4.0, 5.0, 0.0]));
            input.push(0x42);
            install_reader(e, input);
            let (reader, _stream) = stream_owner(e, 0x1e + case.word(0));
            let data = e.mem.alloc(0x140);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this + 4, data);
            args![this, reader].to_vec()
        })
        .goes_by_address(&[
            0x00c8_a230,
            0x00c8_a330,
            0x00cd_ea70,
            0x00cd_eab0,
            0x00cd_ea90,
        ])
        .run()
        .assert_same();
    }
}
mod bhkragdollpenetrationutil_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::rigid_body_serialization::bhkragdollpenetrationutil_link;
    use engine_typed::havok::rigid_body_serialization::BhkRagdollPenetrationUtil;
    use engine_typed::havok::rigid_body_serialization::ConstrainedSystem;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn body_list(e: &mut Engine, base: u32, first_kinds: &[u32], second_kinds: &[u32]) -> u32 {
        let list = e.mem.alloc(0x100);
        let first = e.mem.alloc(0x30 * first_kinds.len().max(1) as u32);
        for (i, kind) in first_kinds.iter().enumerate() {
            let object = kind_object(e, base + 0x100 * i as u32, *kind);
            let item = e.mem.alloc(0x20);
            e.mem.set_u32(item + 0xc, object);
            e.mem.set_u32(first + 0x30 * i as u32, item);
        }
        e.mem.set_u16(list + 0xb0, first_kinds.len() as u16);
        e.mem.set_u32(list + 0xac, first);
        let second = e.mem.alloc(4 * second_kinds.len().max(1) as u32);
        for (i, kind) in second_kinds.iter().enumerate() {
            let object = kind_object(e, base + 0x1000 + 0x100 * i as u32, *kind);
            let item = e.mem.alloc(0x20);
            e.mem.set_u32(item + 0xc, object);
            e.mem.set_u32(second + 4 * i as u32, item);
        }
        e.mem.set_i32(list + 0xb8, second_kinds.len() as i32);
        e.mem.set_u32(list + 0xb4, second);
        list
    }

    fn growing_list(e: &mut Engine, vtable: u32) -> u32 {
        e.register_double(0x0900_0200, |e, a| ret(e.mem.alloc(a[1] * 4)));
        e.register_double(0x0900_0201, |e, a| {
            let old_size = e.mem.u32(a[0] + 8);
            let buffer = e.mem.alloc(a[2] * 4);
            for item in 0..old_size {
                let value = e.mem.u32(a[1] + 4 * item);
                e.mem.set_u32(buffer + 4 * item, value);
            }
            ret(buffer)
        });
        object_with_slots(e, vtable, &[(4, 0x0900_0200), (0xc, 0x0900_0201)])
    }

    fn kind_object(e: &mut Engine, vtable: u32, kind: u32) -> u32 {
        let target = 0x0a00_0000 + (vtable >> 8);
        e.register_double(target, move |_, _| ret(kind));
        object_with_slots(e, vtable, &[(0x20, target)])
    }

    fn object_with_slots(e: &mut Engine, vtable: u32, slots: &[(u32, u32)]) -> u32 {
        let mut table = vec![0u32; 0x40];
        for (offset, target) in slots {
            table[(*offset / 4) as usize] = *target;
        }
        e.put_vtable(vtable, &table);
        let object = e.mem.alloc(0x400);
        e.mem.set_u32(object, vtable);
        object
    }

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    const ACTIVATE: u32 = 0x00c9_c1d0;

    const ARRAY_GROW: u32 = 0x00c9_0940;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const DESTROY_INPUT: u32 = 0x00c7_c030;

    const DETECT_PENETRATION: u32 = 0x00d1_fb00;

    const FILL_POSE: u32 = 0x00ce_18d0;

    const GET_MASS: u32 = 0x00c8_6430;

    const GET_TIMER: u32 = 0x00aa_4d80;

    const HALF: u32 = 0x0101_6248;

    const IMPULSE_BASE: u32 = 0x0126_829c;

    const IMPULSE_LIMIT: u32 = 0x0126_82a8;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const NO_OP: u32 = 0x00a2_9680;

    const ONE: u32 = 0x0101_2068;

    const PREPARE_INPUT: u32 = 0x00cd_9fe0;

    const RESET_DETECTION: u32 = 0x00d1_fa20;

    const SPEED_THRESHOLD: u32 = 0x0104_da4c;

    const THREE: u32 = 0x0101_7718;

    type Vec4 = [f32; 4];

    fn load_vec(e: &Engine, address: u32) -> Vec4 {
        [
            e.mem.f32(address),
            e.mem.f32(address + 4),
            e.mem.f32(address + 8),
            e.mem.f32(address + 12),
        ]
    }

    fn store_vec(e: &mut Engine, address: u32, vector: Vec4) {
        for (lane, value) in vector.iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, *value);
        }
    }

    fn detection_answers(e: &mut Engine, answer: u8) -> Rc<RefCell<Vec<Vec<u32>>>> {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let sink = seen.clone();
        e.register_double(DETECT_PENETRATION, move |e, a| {
            let input = a[2];
            sink.borrow_mut().push(vec![
                e.mem.u32(input),
                e.mem.u32(input + 0x14),
                e.mem.u32(input + 8),
                e.mem.u32(input + 0x20),
                e.mem.u32(input + 0x30),
                input,
                a[3],
            ]);
            e.mem.set_u8(a[1], answer);
            ret(a[1])
        });
        seen
    }

    fn put_vec(e: &mut Engine, address: u32, v: Vec4) {
        store_vec(e, address, v);
    }

    fn rig(e: &mut Engine) -> Rig {
        install_heap(e);
        let world = e.mem.alloc(0x400);
        e.mem.set_u32(world + 0x350, 0x5151);
        let body = e.mem.alloc(0x240);
        e.mem.set_u32(body + 8, world);
        e.mem.set_u8(body + 0xe8, 1);
        let wrapper = object_with_slots(e, 0x0300_0000, &[(0xc4, 0x0900_0300)]);
        e.mem.set_u32(wrapper + 8, body);
        e.mem.set_u32(body + 0xc, wrapper);
        e.register(0x0900_0300, |_, _| Ret::default());
        let phantom =
            object_with_slots(e, 0x0300_0100, &[(0x94, 0x0900_0310), (0x9c, 0x0900_0311)]);
        e.register_double(0x0900_0310, move |_, _| ret(world));
        e.register(0x0900_0311, |_, _| Ret::default());
        let skeleton = e.mem.alloc(0x40);
        e.mem.set_u32(skeleton + 0x1c, 1);
        e.mem.set_u32(skeleton + 0x34, 2);
        let instance = e.mem.alloc(0x40);
        let bodies = e.mem.alloc(4);
        e.mem.set_u32(bodies, body);
        let map = e.mem.alloc(4);
        e.mem.set_u32(instance + 8, bodies);
        e.mem.set_u32(instance + 0xc, 1);
        e.mem.set_u32(instance + 0x20, map);
        e.mem.set_u32(instance + 0x2c, skeleton);
        let detector = e.mem.alloc(0x40);
        let flags = e.mem.alloc(4);
        e.mem.set_u32(flags, 1);
        e.mem.set_u32(detector + 0x18, flags);
        e.mem.set_u32(detector + 0x1c, 1);
        let penetrated = e.mem.alloc(0x30);
        put_vec(e, penetrated + 0x10, [1.0, 2.0, 3.0, 0.0]);
        put_vec(e, penetrated + 0x20, [0.0, 0.0, 1.0, 0.0]);
        let system = e.new_object::<ConstrainedSystem>();
        e.set(
            system,
            ConstrainedSystem::pRagdollInstance,
            Ptr::new(instance),
        );
        e.set(
            system,
            ConstrainedSystem::pBoundingPhantom,
            Ptr::new(phantom),
        );
        e.set(
            system,
            ConstrainedSystem::pDetectionUtil,
            Ptr::new(detector),
        );
        e.set(
            system,
            ConstrainedSystem::penetratedBones,
            Ptr::new(penetrated),
        );
        e.set(system, ConstrainedSystem::penetratedBonesSize, 1);
        let util = e.new_object::<BhkRagdollPenetrationUtil>();
        let systems = e.mem.alloc(4);
        e.mem.set_u32(systems, system.addr());
        e.set(
            util,
            BhkRagdollPenetrationUtil::pActiveSystems,
            Ptr::new(systems),
        );
        e.set(util, BhkRagdollPenetrationUtil::iActiveSystemsSize, 1);
        e.set(util, BhkRagdollPenetrationUtil::timerStart, 0);
        e.set(util, BhkRagdollPenetrationUtil::timerLimit, 1_000_000);
        e.register(GET_TIMER, |_, _| 5u64.into_ret());
        e.register(RESET_DETECTION, |_, _| Ret::default());
        e.register(NO_OP, |_, _| Ret::default());
        e.register(ACTIVATE, |_, _| Ret::default());
        e.register(FILL_POSE, |_, _| Ret::default());
        e.register(DESTROY_INPUT, |_, _| Ret::default());
        e.register_double(PREPARE_INPUT, |_, a| ret(a[0] + 0x10));

        let mut table = vec![0u32; 0x20];
        table[0x50 / 4] = 0x0900_0320;
        e.put_vtable(0x0300_0200, &table);
        e.mem.set_u32(body + 0xe0, 0x0300_0200);
        e.set_global(SPEED_THRESHOLD, 1.1920929e-7f32);
        e.set_global(IMPULSE_BASE, 2.0f32);
        e.set_global(IMPULSE_LIMIT, 100.0f32);
        e.set_global(HALF, 0.5f32);
        e.set_global(THREE, 3.0f32);
        e.set_global(ONE, 1.0f32);
        e.register_double(GET_MASS, |_, _| Ret {
            st0: 4.0,
            ..Ret::default()
        });
        Rig { util, body }
    }

    struct Rig {
        util: Ptr<BhkRagdollPenetrationUtil>,
        body: u32,
    }

    fn install_heap(e: &mut Engine) {
        let allocator = object_with_slots(
            e,
            0x0200_0100,
            &[
                (4, 0x0900_0010),
                (8, 0x0900_0011),
                (0xc, 0x0900_0012),
                (0x10, 0x0900_0013),
            ],
        );
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
        e.register_double(0x0900_0010, |e, a| ret(e.mem.alloc(a[1])));
        e.register(0x0900_0011, |_, _| Ret::default());
        e.register_double(0x0900_0012, |e, a| {
            let requested = e.mem.u32(a[1]);
            ret(e.mem.alloc(requested))
        });
        e.register(0x0900_0013, |_, _| Ret::default());

        e.register_double(ARRAY_RESERVE, |e, a| {
            let buffer = e.mem.alloc(a[2] * a[3]);
            e.mem.set_u32(a[1], buffer);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        e.register_double(ARRAY_GROW, |e, a| {
            let size = e.mem.u32(a[1] + 4);
            let buffer = e.mem.alloc(16 * a[2].max(1));
            for item in 0..size {
                let value = e.mem.u32(e.mem.u32(a[1]) + 4 * item);
                e.mem.set_u32(buffer + 4 * item, value);
            }
            e.mem.set_u32(a[1], buffer);
            e.mem.set_u32(a[1] + 8, 4);
            Ret::default()
        });
    }

    const HEAP_FREE: u32 = 0x00aa_4060;

    const SYSTEM_ARRAY_VTABLE: u32 = 0x010c_7310;

    fn util_with_systems(e: &mut Engine) -> (Ptr<BhkRagdollPenetrationUtil>, Vec<u32>, u32) {
        let util = e.new_object::<BhkRagdollPenetrationUtil>();
        util_with_systems_at(e, util)
    }

    fn util_with_systems_at(
        e: &mut Engine,
        util: Ptr<BhkRagdollPenetrationUtil>,
    ) -> (Ptr<BhkRagdollPenetrationUtil>, Vec<u32>, u32) {
        install_heap(e);
        e.register(0x0900_0800, |_, _| Ret::default());
        e.put_vtable(SYSTEM_ARRAY_VTABLE, &[0, 0, 0x0900_0800]);
        e.mem.set_u32(util.addr() + 4, SYSTEM_ARRAY_VTABLE);
        let buffer = e.mem.alloc(8);
        let mut systems = vec![];
        for i in 0..2 {
            let system = e.new_object::<ConstrainedSystem>();
            e.set(
                system,
                ConstrainedSystem::penetratedBonesCapacity,
                0x8000_0000,
            );
            e.mem.set_u32(buffer + 4 * i, system.addr());
            systems.push(system.addr());
        }
        e.set(
            util,
            BhkRagdollPenetrationUtil::pActiveSystems,
            Ptr::new(buffer),
        );
        e.set(util, BhkRagdollPenetrationUtil::iActiveSystemsSize, 2);
        e.set(util, BhkRagdollPenetrationUtil::iActiveSystemsReserved, 2);
        e.set(util, BhkRagdollPenetrationUtil::timerLimit, 77);
        e.register(HEAP_FREE, |_, _| Ret::default());
        (util, systems, buffer)
    }

    #[test]
    fn the_filter_pushes_the_second_field_of_entries_that_fail_both_tests() {
        Diff::new(entry!(0x00ca_1080, bhkragdollpenetrationutil_link::the_filter_pushes_the_second_field_of_entries_that_fail_both_tests(Ptr, Ptr, Ptr))).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let entries: [(&[u32], &[u32], bool); 4] = [
            (&[7], &[0xb], true),
            (&[0xb], &[0xb], false),
            (&[7], &[5], false),
            (&[], &[], false),
        ];
        let data = e.mem.alloc(16);
        for (i, (first, second, _)) in entries.iter().enumerate() {
            let entry = body_list(e, 0x0300_0000 + 0x10000 * i as u32, first, second);
            e.mem.set_u32(entry + 0xc, 0x5000 + i as u32);
            e.mem.set_u32(data + 4 * i as u32, entry);
        }
        let source = e.mem.alloc(16);
        e.mem.set_u32(source, data);
        e.mem.set_i32(source + 4, 4);
        let list = growing_list(e, 0x0300_f000);
args![0x1234u32+case.word(0), source, list].to_vec()
}).run().assert_same();
    }

    #[test]
    fn bhk_ragdoll_penetration_util_update() {
        Diff::new(entry!(
            0x00ca_1410,
            bhkragdollpenetrationutil_link::bhk_ragdoll_penetration_util_update(
                Ptr<BhkRagdollPenetrationUtil>,
            )
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00c9_08c0,
            0x00cd_9fe0,
            0x00ce_18d0,
            0x00c8_6430,
            0x00c9_c1d0,
            0x00c7_c030,
            0x00d1_fb00,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let rig = rig(e);
            let _seen = detection_answers(e, 1 - case.word(0) as u8);
            put_vec(e, rig.body + 0x140, [0.0, 2.0, 0.0, 0.0]);
            put_vec(e, rig.body + 0x1c0, [0.0, 1.0, 0.0, 0.0]);
            put_vec(e, rig.body + 0x1b0, [0.0, 0.0, 2.0, 0.0]);
            let pushes = Rc::new(RefCell::new(Vec::new()));
            let sink = pushes.clone();
            e.register_double(0x0900_0320, move |e, a| {
                sink.borrow_mut()
                    .push((load_vec(e, a[1]), load_vec(e, a[2])));
                Ret::default()
            });

            args![rig.util].to_vec()
        })
        .goes_by_address(&[0x00a2_9680])
        .goes_by_address(&[0x00aa_4d80])
        .goes_by_address(&[0x00d1_fa20])
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_ragdoll_penetration_util_clear() {
        Diff::new(entry!(
            0x00ca_20e0,
            bhkragdollpenetrationutil_link::bhk_ragdoll_penetration_util_clear(
                Ptr<BhkRagdollPenetrationUtil>,
            )
        ))
        .goes_by_address(&[0x00ca_2020])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (util, _systems, _buffer) = util_with_systems(e);

            e.set(
                util,
                BhkRagdollPenetrationUtil::iActiveSystemsSize,
                2 - case.word(0),
            );
            args![util].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn the_destructor_body_clears_and_ends_with_the_interface_vtable() {
        Diff::new(entry!(0x00ca_2140, bhkragdollpenetrationutil_link::the_destructor_body_clears_and_ends_with_the_interface_vtable(Ptr<BhkRagdollPenetrationUtil>))).goes_by_address(&[0x00ca_20e0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        let (util, _systems, _) = util_with_systems(e);
e.set(util,BhkRagdollPenetrationUtil::iActiveSystemsSize,2-case.word(0)); args![util].to_vec()
}).run().assert_same();
    }
}
mod bhkragdollconstraint_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::rigid_body_serialization::bhkragdollconstraint_object;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn returning(e: &mut Engine, log: &Log, address: u32, value: u32) {
        let kept = Rc::clone(log);
        e.register_double(address, move |_, a| {
            kept.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
    }

    const COUNT_CONSTRAINT: u32 = 0x0126_8188;

    const COUNT_RAGDOLL_CONSTRAINT: u32 = 0x0126_860c;

    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;

    const BASE_REF_CONSTRUCT: u32 = 0x00a5_d3a0;

    #[test]
    fn factory_builds_the_object_or_answers_null() {
        Diff::new(entry!(0x00cc_67a0, bhkragdollconstraint_object::factory_builds_the_object_or_answers_null() -> Ptr))

            .goes_by_address(&[0x00c8_7c30])
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let quiet: &[u32] = &[BASE_REF_CONSTRUCT];

                e.map(0x0100_0000, 0x0030_0000);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                for &address in quiet {
                    returning(e, &log, address, 0);
                }
                let block = e.mem.alloc(0x10);
                returning(e, &log, HEAP_ALLOCATE, if case.word(0)==0 {block}else{0});
                e.set_global(COUNT_CONSTRAINT, 7u32);
                e.set_global(COUNT_RAGDOLL_CONSTRAINT, 9u32);
                e.mem.set_u32(block + 0xc, 0x1234);
                args![].to_vec()
            })
            .goes_by_address(&[0x00aa_13e0])
            .run()
            .assert_same();
    }
}
mod bhkragdolllimitsconstraint_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::rigid_body_serialization::bhkragdolllimitsconstraint_object;
    use engine_typed::havok::HAVOK;
    fn wrapper_with_data(e: &mut Engine) -> (u32, u32) {
        let this = e.mem.alloc(0x20);
        let data = e.mem.alloc(0xd0);
        e.mem.set_u32(this + 4, data);
        for word in 0..24u32 {
            e.mem.set_u32(data + 0x20 + 4 * word, 0x100 + word);
        }
        for (offset, value) in [
            (0xa0u32, 1.0f32),
            (0xb0, 2.0),
            (0xb4, 3.0),
            (0x88, 4.0),
            (0x8c, 5.0),
        ] {
            e.mem.set_f32(data + offset, value);
        }
        (this, data)
    }

    const COUNT_BASE: u32 = 0x0126_8188;

    const COUNT_CLASS: u32 = 0x0126_8600;

    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;

    const BASE_REF_CONSTRUCT: u32 = 0x00a5_d3a0;

    fn map_counters(e: &mut Engine) {
        for counter in [COUNT_BASE, COUNT_CLASS] {
            e.map(counter, 4);
            e.set_global(counter, 10u32);
        }
    }

    fn nothing(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }

    const CLONE_LOCK: u32 = 0x00c8_76f0;

    const CLONE_UNLOCK: u32 = 0x00c8_7700;

    const CONSTRAINT_COPY_MEMBERS: u32 = 0x00c8_9730;

    const CONSTRAINT_CINFO_GET_VIEWER_STRINGS: u32 = 0x00c8_a560;

    const STRINGS_SET_AT: u32 = 0x0096_ae90;

    const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;

    #[test]
    fn new_builds_the_object_and_counts_it_or_answers_zero() {
        Diff::new(entry!(0x00cc_60b0, bhkragdolllimitsconstraint_object::new_builds_the_object_and_counts_it_or_answers_zero() -> u32))

            .goes_by_address(&[0x00c8_7c30])
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                map_counters(e);
                let block = e.mem.alloc(0x10);
                let block=if case.word(0)==0{block}else{0}; e.register_double(HEAP_ALLOCATE, move |_, _| Ret {
                    eax: block,
                    ..Ret::default()
                });
                e.register(BASE_REF_CONSTRUCT, nothing);

                args![].to_vec()
            })
            .goes_by_address(&[0x00aa_13e0])
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_ragdoll_limits_constraint_create_clone() {
        Diff::new(entry!(0x00cc_6140, bhkragdolllimitsconstraint_object::bhk_ragdoll_limits_constraint_create_clone(Ptr, u32) -> u32))

            .goes_by_address(&[0x00c8_7c30])
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                map_counters(e);
                let block = e.mem.alloc(0x10);
                e.register_double(HEAP_ALLOCATE, move |_, _| Ret {
                    eax: block,
                    ..Ret::default()
                });
                for address in [
                    BASE_REF_CONSTRUCT,
                    CLONE_LOCK,
                    CLONE_UNLOCK,
                    CONSTRAINT_COPY_MEMBERS,
                ] {
                    e.register(address, nothing);
                }
                let this = e.mem.alloc(0x18);

                args![this, 0x7700u32+case.word(0)].to_vec()
            })
            .goes_by_address(&[0x00c8_76f0, 0x00aa_13e0, 0x00c8_9730, 0x00c8_7700])
            .run()
            .assert_same();
    }

    #[test]
    fn hk_ragdoll_limits_constraint_cinfo_get_viewer_strings() {
        Diff::new(entry!(0x00cc_6540, bhkragdolllimitsconstraint_object::hk_ragdoll_limits_constraint_cinfo_get_viewer_strings(Ptr, Ptr)))
            .family_with_doubles(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let (this, data) = wrapper_with_data(e);
                e.mem.set_u32(data + 0xb0, if case.word(0)==0{0x7f80_0001}else{0});
                let array = e.mem.alloc(0x10);
                e.mem.set_u16(array + 8, 64);
                e.register(CONSTRAINT_CINFO_GET_VIEWER_STRINGS, nothing);
                e.register(VIEWER_STRING_FLOAT, |_, a| Ret {
                    eax: 0x3000 + a[0] % 0x100,
                    ..Ret::default()
                });
                e.register_double(STRINGS_SET_AT, |e, a| {
                    let text = e.mem.u32(a[2]);
                    e.mem.set_u32(0x0900_1000 + 4 * a[1], text);
                    let size = e.mem.u16(a[0] + 0xa);
                    e.mem.set_u16(a[0] + 0xa, size + 1);
                    Ret::default()
                });
                e.map(0x0900_1000, 0x100);

                args![this, array].to_vec()
            })
            .goes_by_address(&[0x0096_ae90, 0x00a7_d550])
            .run()
            .assert_same();
    }
}
mod bhkragdollpenetrationutil_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::rigid_body_serialization::bhkragdollpenetrationutil_object;
    use engine_typed::havok::rigid_body_serialization::BhkRagdollPenetrationUtil;
    use engine_typed::havok::rigid_body_serialization::ConstrainedSystem;
    use engine_typed::havok::HAVOK;
    const BUDGET_SECONDS: u32 = 0x0126_82b4;

    const FLOAT_TO_INT64: u32 = 0x00ec_62f6;

    const GET_TIMER: u32 = 0x00aa_4d80;

    const MILLISECONDS: u32 = 0x0101_7b70;

    const RESET_DETECTION: u32 = 0x00d1_fa20;

    const TICK_SCALE: u32 = 0x011a_c39c;

    fn copy_arrays(e: &mut Engine, words: &[u32]) -> (u32, u32) {
        let source = e.mem.alloc(0x10);
        let data = e.mem.alloc(4 * words.len().max(1) as u32);
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *word);
        }
        e.mem.set_u32(source + 4, data);
        e.mem.set_u32(source + 8, words.len() as u32);
        e.register_double(0x0900_0400, |e, a| ret(e.mem.alloc(a[1] * 4)));
        e.register(0x0900_0401, |_, _| Ret::default());
        let target = object_with_slots(e, 0x0200_0600, &[(4, 0x0900_0400), (8, 0x0900_0401)]);
        (source, target)
    }

    fn object_with_slots(e: &mut Engine, vtable: u32, slots: &[(u32, u32)]) -> u32 {
        let mut table = vec![0u32; 0x40];
        for (offset, target) in slots {
            table[(*offset / 4) as usize] = *target;
        }
        e.put_vtable(vtable, &table);
        let object = e.mem.alloc(0x400);
        e.mem.set_u32(object, vtable);
        object
    }

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    #[test]
    fn restarting_detection_marks_every_system_and_resets_the_timer() {
        use bhkragdollpenetrationutil_object::restarting_detection_marks_every_system_and_resets_the_timer as restart;
        const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
        Diff::new(entry!(0x00ca_0cd0, restart(Ptr<BhkRagdollPenetrationUtil>)))
            .control_words(ROUNDING_BY_THREAD)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let util = e.new_object::<BhkRagdollPenetrationUtil>();
                let systems = e.mem.alloc(8);
                for i in 0..2 {
                    let detector = e.mem.alloc(0x40);
                    let system = e.new_object::<ConstrainedSystem>();
                    e.set(
                        system,
                        ConstrainedSystem::pDetectionUtil,
                        Ptr::new(detector),
                    );
                    e.mem.set_u32(systems + 4 * i, system.addr());
                }
                e.set(
                    util,
                    BhkRagdollPenetrationUtil::pActiveSystems,
                    Ptr::new(systems),
                );
                e.set(
                    util,
                    BhkRagdollPenetrationUtil::iActiveSystemsSize,
                    if case.word(0) == 3 { 0 } else { 2 },
                );
                e.register(RESET_DETECTION, |_, _| Ret::default());
                let seconds = [0.5f32, 1.5, 0.173_219, 0.000_913_7][case.word(0) as usize];
                e.set_global(BUDGET_SECONDS, seconds);
                e.set_global(MILLISECONDS, 1000.0f64);
                e.set_global(
                    TICK_SCALE,
                    if case.word(0) < 2 { 2.0f32 } else { 65_535.75 },
                );
                e.register(GET_TIMER, |_, _| 12345u64.into_ret());
                e.register_double(FLOAT_TO_INT64, |_, a| {
                    let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
                    (value as u64).into_ret()
                });

                args![util].to_vec()
            })
            .goes_by_address(&[0x00ec_62f6])
            .goes_by_address(&[0x00aa_4d80])
            .goes_by_address(&[0x00d1_fa20])
            .run()
            .assert_same();
    }

    #[test]
    fn copying_an_array_resizes_the_target_and_copies_the_words() {
        Diff::new(entry!(0x00ca_0e60, bhkragdollpenetrationutil_object::copying_an_array_resizes_the_target_and_copies_the_words(Ptr, Ptr)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let (source, target) = copy_arrays(e, &[7, 8, 9+case.word(0)]);

                args![source, target].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod bhkrigidbodyt_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::rigid_body_serialization::bhkrigidbodyt_object;
    use std::cell::RefCell;
    use std::rc::Rc;
    type Vector = [f32; 4];

    fn store_vector(e: &mut Engine, address: u32, vector: Vector) {
        for (lane, value) in vector.into_iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, value);
        }
    }

    fn body_t(e: &mut Engine, slots: &[(u32, u32)], rotation: Vector, offset: Vector) -> u32 {
        let table = vtable_with(e, slots);
        let this = object_with(e, table);
        let havok = e.mem.alloc(0x200);
        e.mem.set_u32(this + 8, havok);
        store_vector(e, this + 0x20, rotation);
        store_vector(e, this + 0x30, offset);
        this
    }

    fn object_with(e: &mut Engine, table: u32) -> u32 {
        let object = e.mem.alloc(0x100);
        e.mem.set_u32(object, table);
        object
    }

    fn vtable_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (offset, target) in slots {
            e.mem.set_u32(table + offset, *target);
        }
        table
    }

    const RIGID_BODY_SET_POSITION: u32 = 0x00c8_d170;

    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;

    const ROTATION_FROM_QUATERNION: u32 = 0x00cb_2d90;

    const GET_ROTATION_SLOT: u32 = 0x7fff_00d8;

    const ROTATION_BIAS: u32 = 0x010c_71e0;

    fn load_vector(e: &Engine, address: u32) -> Vector {
        [0, 4, 8, 12].map(|lane| e.mem.f32(address + lane))
    }

    fn half_turn_body(e: &mut Engine) -> u32 {
        set_bias(e);
        e.register(GET_ROTATION_SLOT, |e, a| {
            store_vector(e, a[1], [0.0, 0.0, 1.0, 0.0]);
            Ret::default()
        });
        body_t(
            e,
            &[(0xd8, GET_ROTATION_SLOT)],
            [0.0; 4],
            [1.0, 2.0, 3.0, 0.0],
        )
    }

    fn record_vectors(e: &mut Engine, address: u32, vectors: Vec<usize>, answer: u32) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(vec![]));
        let sink = Rc::clone(&seen);
        e.register_double(address, move |e, a| {
            let read = vectors
                .iter()
                .map(|index| load_vector(e, a[*index]))
                .collect();
            sink.borrow_mut().push((a.to_vec(), read));
            answer.into_ret()
        });
        seen
    }

    type Seen = Rc<RefCell<Vec<(Vec<u32>, Vec<Vector>)>>>;

    fn set_bias(e: &mut Engine) {
        store_vector(e, ROTATION_BIAS, [-0.5; 4]);
    }

    const QUATERNION_NORMALIZE: u32 = 0x0056_11c0;

    const RIGID_BODY_SET_POS_ROT: u32 = 0x00c8_d1d0;

    const FIXED_STRING_ASSIGN: u32 = 0x00a5_b690;

    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;

    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

    const NI_MATRIX_FROM_ROTATION: u32 = 0x0062_4b10;

    const NI_POINT3_FROM_VECTOR: u32 = 0x0045_8620;

    const NODE_CONSTRUCT: u32 = 0x00a5_ecb0;

    const NODE_UPDATE: u32 = 0x00a5_9c60;

    const OBJECT_SET_NAME: u32 = 0x00a5_b950;

    const RIGID_BODY_CREATE_DISPLAY_GEOMETRY: u32 = 0x00c8_d2f0;

    const SCOPE_WORD: u32 = 0x2b4;

    fn display_doubles(e: &mut Engine) {
        const MATRIX_WORDS: [u32; 9] = [1, 2, 3, 4, 5, 6, 7, 8, 9];
        interlocked(e);
        e.register(HEAP_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(NODE_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(NODE_UPDATE, |_, _| Ret::default());
        e.register(FIXED_STRING_ASSIGN, |e, _| {
            let block = e.mem.alloc(0x10);
            e.mem.set_u32(block, 5);
            (block + 8).into_ret()
        });
        e.register(OBJECT_SET_NAME, |_, _| Ret::default());
        e.register(ROTATION_FROM_QUATERNION, |_, _| Ret::default());
        e.register(NI_MATRIX_FROM_ROTATION, |e, a| {
            for (index, word) in MATRIX_WORDS.into_iter().enumerate() {
                e.mem.set_u32(a[0] + 4 * index as u32, word);
            }
            Ret::default()
        });
        e.register(NI_POINT3_FROM_VECTOR, |e, a| {
            for axis in 0..3 {
                let value = e.mem.u32(a[1] + 4 * axis);
                e.mem.set_u32(a[0] + 4 * axis, value);
            }
            Ret::default()
        });
        e.register(RIGID_BODY_CREATE_DISPLAY_GEOMETRY, |e, _| {
            let word = e.tls() + SCOPE_WORD;
            assert_eq!(e.mem.u32(word), 0x10);
            0x1234u32.into_ret()
        });
    }

    fn interlocked(e: &mut Engine) {
        e.register(INTERLOCKED_INCREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_add(1);
            e.mem.set_u32(a[0], value);
            value.into_ret()
        });
        e.register(INTERLOCKED_DECREMENT, |e, a| {
            let value = e.mem.u32(a[0]).wrapping_sub(1);
            e.mem.set_u32(a[0], value);
            value.into_ret()
        });
    }

    const CLASS_RTTI: u32 = 0x0126_83c8;

    const RIGID_BODY_GET_VIEWER_STRINGS: u32 = 0x00c8_f870;

    const STRINGS_GROW: u32 = 0x0096_ad30;

    const STRINGS_SET_AT: u32 = 0x0096_ae90;

    const VIEWER_STRING_CLASS: u32 = 0x00a7_d330;

    const VIEWER_STRING_POINT: u32 = 0x00a5_9af0;

    const VIEWER_STRING_QUATERNION: u32 = 0x00a6_e190;

    #[test]
    fn bhk_rigid_body_t_set_position() {
        Diff::new(entry!(
            0x00cb_3480,
            bhkrigidbodyt_object::bhk_rigid_body_t_set_position(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let _set = record_vectors(e, RIGID_BODY_SET_POSITION, vec![1], 0);
            let this = half_turn_body(e);
            let position = e.mem.alloc(0x10);
            store_vector(e, position, [10.0, 20.0, 30.0 + case.word(0) as f32, 0.0]);
            args![this, position].to_vec()
        })
        .goes_by_address(&[0x00c8_d170])
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_rigid_body_t_set_pos_rot() {
        Diff::new(entry!(
            0x00cb_3570,
            bhkrigidbodyt_object::bhk_rigid_body_t_set_pos_rot(Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c6_6320, 0x0056_11c0, 0x00c8_d1d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            set_bias(e);
            e.register(QUATERNION_SET_MUL, |e, a| {
                store_vector(e, a[0], [0.0, 0.0, 3.0, 4.0]);
                Ret::default()
            });
            e.register(QUATERNION_NORMALIZE, |_, _| Ret::default());
            let _set = record_vectors(e, RIGID_BODY_SET_POS_ROT, vec![1, 2], 0);
            let this = body_t(e, &[], [1.0, 2.0, 3.0, 4.0], [1.0, 2.0, 3.0, 0.0]);
            let position = e.mem.alloc(0x10);
            store_vector(e, position, [10.0, 20.0, 30.0 + case.word(0) as f32, 0.0]);
            let rotation = e.mem.alloc(0x10);
            store_vector(e, rotation, [0.0, 0.0, 1.0, 0.0]);
            args![this, position, rotation].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_rigid_body_t_create_display_geometry() {
        Diff::new(entry!(0x00cb_3650, bhkrigidbodyt_object::bhk_rigid_body_t_create_display_geometry(Ptr, u32) -> u32))

            .goes_by_address(&[0x00cb_2d90,0x00c8_d2f0, 0x00a5_b950]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);

                display_doubles(e);
                let word = e.tls() + SCOPE_WORD;
                e.mem.set_u32(word, 7);
                let this = body_t(e, &[], [0.0; 4], [1.5, 2.5, 3.5, 4.5+case.word(0) as f32]);
                args![this, 0u32].to_vec()
            })
            .goes_by_address(&[0x00aa_13e0, 0x00a5_ecb0, 0x0045_8620])
            .goes_by_address(&[0x0062_4b10])
.run()
            .assert_same();
    }

    #[test]
    fn bhk_rigid_body_t_get_viewer_strings() {
        Diff::new(entry!(
            0x00cb_3b20,
            bhkrigidbodyt_object::bhk_rigid_body_t_get_viewer_strings(Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(RIGID_BODY_GET_VIEWER_STRINGS, |_, _| Ret::default());
            e.register(VIEWER_STRING_CLASS, |_, _| 0xaaau32.into_ret());
            e.mem.set_u32(CLASS_RTTI, 0x4242);
            e.register(NI_POINT3_FROM_VECTOR, |e, a| {
                for axis in 0..3 {
                    let value = e.mem.u32(a[1] + 4 * axis);
                    e.mem.set_u32(a[0] + 4 * axis, value);
                }
                Ret::default()
            });
            let _rotation = record_vectors(e, VIEWER_STRING_QUATERNION, vec![0], 0xbbb);
            let _position = record_vectors(e, VIEWER_STRING_POINT, vec![0], 0xccc);
            e.register(STRINGS_GROW, |e, a| {
                e.mem.set_u16(a[0] + 8, 5);
                Ret::default()
            });
            let stored = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&stored);
            e.register_double(STRINGS_SET_AT, move |e, a| {
                sink.borrow_mut().push((a[1], e.mem.u32(a[2])));
                e.mem.set_u16(a[0] + 0xa, a[1] as u16 + 1);
                Ret::default()
            });
            let this = body_t(e, &[], [0.0; 4], [1.5, 2.5, 3.5, 4.5]);
            e.mem.set_u32(this + 0x20, 0x7fa0_0001);
            e.mem.set_f32(this + 0x24, 2.0);
            e.mem.set_f32(this + 0x28, 3.0);
            e.mem.set_f32(this + 0x2c, 4.0);
            let strings = e.mem.alloc(0x20);
            e.mem.set_u16(strings + 8, 1);
            e.mem.set_u16(strings + 0xe, 4);
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 9 + case.word(0));
            args![this, strings].to_vec()
        })
        .goes_by_address(&[
            0x00c8_f870,
            0x0096_ae90,
            0x0045_8620,
            0x00a6_e190,
            0x00a5_9af0,
            0x00a7_d330,
        ])
        .goes_by_address(&[0x0096_ad30])
        .run()
        .assert_same();
    }
}
mod bhkserializable_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::rigid_body_serialization::bhkserializable_object;
    use engine_typed::havok::HAVOK;
    const NI_COPY_MEMBERS: u32 = 0x00a5_d450;

    fn object(e: &mut Engine) -> u32 {
        e.put_vtable(
            OBJECT_VTABLE,
            &(0..0x30)
                .map(|slot| match slot * 4 {
                    0x8c => SET_HK_OBJECT_SLOT,
                    0x94 => GET_WORLD_SLOT,
                    0xa0 => REMOVE_SLOT,
                    0xa4 => POST_INIT_SLOT,
                    0xa8 => CINFO_SIZE_SLOT,
                    0xac => LOAD_CINFO_SLOT,
                    0xb0 => SET_CINFO_SLOT,
                    0xb4 => CREATE_CINFO_SLOT,
                    _ => 0,
                })
                .collect::<Vec<u32>>(),
        );
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, OBJECT_VTABLE);
        this
    }

    fn virtual_doubles(e: &mut Engine, cinfo: u32, size: u32) {
        e.register_double(CREATE_CINFO_SLOT, move |e, a| {
            e.mem.set_u8(a[1], 1);
            cinfo.into_ret()
        });
        e.register_double(CINFO_SIZE_SLOT, move |_, _| size.into_ret());
        for slot in [
            SET_HK_OBJECT_SLOT,
            REMOVE_SLOT,
            POST_INIT_SLOT,
            LOAD_CINFO_SLOT,
            SET_CINFO_SLOT,
        ] {
            e.register(slot, |_, _| Ret::default());
        }
    }

    const CINFO_SIZE_SLOT: u32 = 0x7000_00a8;

    const CREATE_CINFO_SLOT: u32 = 0x7000_00b4;

    const GET_WORLD_SLOT: u32 = 0x7000_0094;

    const LOAD_CINFO_SLOT: u32 = 0x7000_00ac;

    const OBJECT_VTABLE: u32 = 0x7001_1000;

    const POST_INIT_SLOT: u32 = 0x7000_00a4;

    const REMOVE_SLOT: u32 = 0x7000_00a0;

    const SET_CINFO_SLOT: u32 = 0x7000_00b0;

    const SET_HK_OBJECT_SLOT: u32 = 0x7000_008c;

    #[test]
    fn bhk_serializable_copy_members() {
        Diff::new(entry!(
            0x00c8_7600,
            bhkserializable_object::bhk_serializable_copy_members(Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00a5_d450])
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(NI_COPY_MEMBERS, |_, _| Ret::default());
            virtual_doubles(e, 0x5000, 0);
            let this = object(e);
            let clone = object(e);
            args![this, clone, 0x9999u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkprismaticconstraint_record {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::rigid_body_serialization::bhkprismaticconstraint_record;
    use engine_typed::havok::rigid_body_serialization::BhkPrismaticConstraint;
    use engine_typed::havok::rigid_body_serialization::PrismaticCinfo;
    use engine_typed::havok::HAVOK;
    const BASE_COUNT: u32 = 0x0126_8188;

    const OBJECT_COUNT: u32 = 0x0126_8618;

    const BASE_INIT: u32 = 0x00c8_9dd0;

    const CINFO_CLONE_DATA: u32 = 0x00c8_a1b0;

    const DATA_SET_MOTOR: u32 = 0x00d4_f850;

    const HAVOK_RELEASE: u32 = 0x00c9_05b0;

    fn aligned_block(e: &mut Engine, size: u32) -> u32 {
        let raw = e.mem.alloc(size + 0x10);
        (raw + 0xf) & !0xf
    }

    fn clone_data_fixture(e: &mut Engine) -> (Ptr<PrismaticCinfo>, u32) {
        e.register(CINFO_CLONE_DATA, |_, _| Ret::default());
        e.register(DATA_SET_MOTOR, |_, _| Ret::default());
        e.register(HAVOK_RELEASE, |_, _| Ret::default());
        let this = e.new_object::<PrismaticCinfo>();
        let source = aligned_block(e, 0xd0);
        for word in 0..0x34 {
            e.mem.set_u32(source + 4 * word, 0x1000 + word);
        }
        e.set(this, PrismaticCinfo::data, Ptr::new(source));
        (this, source)
    }

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    const CINFO_LOAD_BINARY: u32 = 0x00c8_a230;

    const CINFO_READ_MOTOR: u32 = 0x00c8_a330;

    fn stream_fixture(e: &mut Engine, version: u32, read: u32, write: u32) -> (u32, u32) {
        let stream = e.mem.alloc(0x260);
        let io = e.mem.alloc(0x20);
        e.mem.set_u32(stream + 4, version);
        e.mem.set_u32(stream + 0x24c, io);
        e.mem.set_u32(stream + 0x250, io);
        e.mem.set_u32(io + 4, 10);
        e.mem.set_u32(io + 8, read);
        e.mem.set_u32(io + 0xc, write);
        (stream, io)
    }

    #[test]
    fn bhk_prismatic_constraint_init() {
        Diff::new(entry!(
            0x00cc_75b0,
            bhkprismaticconstraint_record::bhk_prismatic_constraint_init(
                Ptr<BhkPrismaticConstraint>,
                Ptr,
            )
        ))
        .family_with_doubles(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(BASE_COUNT, 4);
            e.map(OBJECT_COUNT, 4);

            e.register(BASE_INIT, |_, _| Ret::default());
            e.mem.set_u32(BASE_COUNT, case.word(0));
            let this = e.new_object::<BhkPrismaticConstraint>();
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_prismatic_constraint_clone_data() {
        Diff::new(entry!(
            0x00cc_7600,
            bhkprismaticconstraint_record::bhk_prismatic_constraint_clone_data(
                Ptr<PrismaticCinfo>,
                Ptr,
                Ptr,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(BASE_COUNT, 4);
            e.map(OBJECT_COUNT, 4);

            let (this, source) = clone_data_fixture(e);
            let target = aligned_block(e, 0xd0);

            for lane in 0..4 {
                e.mem.set_f32(source + 0x50 + 4 * lane, 1.0 + lane as f32);
                e.mem.set_f32(source + 0x90 + 4 * lane, 10.0 + lane as f32);
            }
            e.mem.set_f32(source + 0xc8, 3.0);
            e.mem.set_f32(source + 0xcc, 4.0);
            e.mem.set_u32(source + 0xb4, 0x7f80_0001);
            e.mem.set_u32(source + 0xac, 0);
            let process = e.mem.alloc(0x20);
            e.mem.set_f32(process + 0x10, 2.0);
            let word = e.tls() + 0x2b4;
            e.mem.set_u32(word, 0x42 + case.word(0));
            args![this, target, process].to_vec()
        })
        .goes_by_address(&[0x00c8_a1b0])
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_prismatic_constraint_load_binary() {
        Diff::new(entry!(
            0x00cc_7a40,
            bhkprismaticconstraint_record::bhk_prismatic_constraint_load_binary(
                Ptr<PrismaticCinfo>,
                Ptr,
            )
        ))
        .goes_by_address(&[0x00d4_f850])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(BASE_COUNT, 4);
            e.map(OBJECT_COUNT, 4);

            e.register(CINFO_LOAD_BINARY, |_, _| Ret::default());
            e.register(DATA_SET_MOTOR, |_, _| Ret::default());
            e.register(HAVOK_RELEASE, |_, _| Ret::default());
            e.register(CINFO_READ_MOTOR, |_, _| ret(0));
            let data = e.mem.alloc(0xd0);
            let this = e.new_object::<PrismaticCinfo>();
            e.set(this, PrismaticCinfo::data, Ptr::new(data));
            e.register(0x7000_0008, |_, _| ret(1));
            let (stream, _) = stream_fixture(e, 0x20, 0x7000_0008, 0x7000_000c);
            e.mem.set_u8(stream + 0x1e5, 1 - case.word(0) as u8);
            args![this, stream].to_vec()
        })
        .goes_by_address(&[0x00c8_a230, 0x00c8_cdb0, 0x00c8_a330])
        .run()
        .assert_same();
    }
}
mod bhkragdollpenetrationutil_record {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::rigid_body_serialization::bhkragdollpenetrationutil_record;
    use engine_typed::havok::rigid_body_serialization::BhkRagdollPenetrationUtil;
    use engine_typed::havok::HAVOK;
    #[test]
    fn construction_empties_the_util_and_keeps_its_group() {
        Diff::new(entry!(0x00ca_0dc0, bhkragdollpenetrationutil_record::construction_empties_the_util_and_keeps_its_group(Ptr<BhkRagdollPenetrationUtil>) -> Ptr<BhkRagdollPenetrationUtil>))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let util = e.new_object::<BhkRagdollPenetrationUtil>();
                for offset in (0..0x30).step_by(4) {
                    e.mem.set_u32(util.addr() + offset, 0xaaaa_aaaa);
                }
                e.mem.set_u32(util.addr() + 8, case.word(0));
                args![util].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod bhkrefobject_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::rigid_body_serialization::bhkrefobject_sdk;
    use engine_typed::havok::HAVOK;
    const NI_GET_VIEWER_STRING: u32 = 0x00a7_d330;

    const NI_GET_VIEWER_STRING_INT: u32 = 0x00a7_d4d0;

    const NI_GET_VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;

    const NI_OBJECT_GET_VIEWER_STRINGS: u32 = 0x00a5_d6e0;

    const REF_OBJECT_RTTI: u32 = 0x0126_8160;

    const SCOPE_WORD: u32 = 0x2b4;

    const SPRINTF_BOUNDED: u32 = 0x0040_6d00;

    const STRINGS_GROW: u32 = 0x0096_ad30;

    const STRINGS_SET_AT: u32 = 0x0096_ae90;

    fn new_log() -> Log {
        Log::default()
    }

    type Log = std::rc::Rc<std::cell::RefCell<Vec<(u32, Vec<u32>)>>>;

    fn install_viewer(e: &mut Engine, log: &Log) -> u32 {
        for address in [
            NI_OBJECT_GET_VIEWER_STRINGS,
            NI_GET_VIEWER_STRING,
            NI_GET_VIEWER_STRING_TEXT,
            NI_GET_VIEWER_STRING_INT,
            SPRINTF_BOUNDED,
        ] {
            let kept = std::rc::Rc::clone(log);
            e.register_double(address, move |e, a| {
                kept.borrow_mut().push((address, a.to_vec()));
                let made = e.mem.u32(0x0900_0000);
                e.mem.set_u32(0x0900_0000, made + 1);
                Ret {
                    eax: made,
                    ..Ret::default()
                }
            });
        }
        e.register_double(STRINGS_GROW, |e, a| {
            e.mem.set_u16(a[0] + 8, a[1] as u16);
            Ret::default()
        });
        e.register_double(STRINGS_SET_AT, |e, a| {
            let table = e.mem.u32(a[0] + 4);
            let value = e.mem.u32(a[2]);
            e.mem.set_u32(table + 4 * a[1], value);
            e.mem.set_u16(a[0] + 0xa, a[1] as u16 + 1);
            Ret::default()
        });
        let array = e.mem.alloc(0x10);
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(array + 4, table);
        e.mem.set_u16(array + 8, 1);
        e.mem.set_u16(array + 0xe, 2);
        array
    }

    #[test]
    fn bhk_ref_object_get_viewer_strings() {
        Diff::new(entry!(
            0x00c8_7de0,
            bhkrefobject_sdk::bhk_ref_object_get_viewer_strings(Ptr, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0126_8000, 0x1000);
            e.map(0x0900_0000, 0x1000);
            e.mem.set_u32(0x0900_0000, 0x100);
            let log = new_log();
            let array = install_viewer(e, &log);
            e.set_global(REF_OBJECT_RTTI, 0x7777u32);
            let word = e.tls() + SCOPE_WORD;
            e.mem.set_u32(word, 3);
            let object = e.mem.alloc(0x10);
            e.mem.set_i16(object + 6, -2 + case.word(0) as i16);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this + 8, object);
            args![this, array].to_vec()
        })
        .goes_by_address(&[0x0096_ae90, 0x0040_6d00, 0x00a5_d6e0, 0x00a7_d330])
        .goes_by_address(&[0x0096_ad30])
        .run()
        .assert_same();
    }
}
mod bhkragdollpenetrationutil_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::rigid_body_serialization::bhkragdollpenetrationutil_service;
    const ARRAY_GROW: u32 = 0x00c9_0940;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const DYNAMIC_CAST: u32 = 0x0065_3290;

    const GET_PROPERTY: u32 = 0x00c8_5ef0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const NODE_BODY_TYPE: u32 = 0x0126_81c0;

    const NODE_CAST_TYPE: u32 = 0x011f_4428;

    const NODE_OWNER_TYPE: u32 = 0x0126_7e64;

    fn install_heap(e: &mut Engine) {
        let allocator = object_with_slots(
            e,
            0x0200_0100,
            &[
                (4, 0x0900_0010),
                (8, 0x0900_0011),
                (0xc, 0x0900_0012),
                (0x10, 0x0900_0013),
            ],
        );
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
        e.register_double(0x0900_0010, |e, a| ret(e.mem.alloc(a[1])));
        e.register(0x0900_0011, |_, _| Ret::default());
        e.register_double(0x0900_0012, |e, a| {
            let requested = e.mem.u32(a[1]);
            ret(e.mem.alloc(requested))
        });
        e.register(0x0900_0013, |_, _| Ret::default());

        e.register_double(ARRAY_RESERVE, |e, a| {
            let buffer = e.mem.alloc(a[2] * a[3]);
            e.mem.set_u32(a[1], buffer);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        e.register_double(ARRAY_GROW, |e, a| {
            let size = e.mem.u32(a[1] + 4);
            let buffer = e.mem.alloc(16 * a[2].max(1));
            for item in 0..size {
                let value = e.mem.u32(e.mem.u32(a[1]) + 4 * item);
                e.mem.set_u32(buffer + 4 * item, value);
            }
            e.mem.set_u32(a[1], buffer);
            e.mem.set_u32(a[1] + 8, 4);
            Ret::default()
        });
    }

    fn object_with_slots(e: &mut Engine, vtable: u32, slots: &[(u32, u32)]) -> u32 {
        let mut table = vec![0u32; 0x40];
        for (offset, target) in slots {
            table[(*offset / 4) as usize] = *target;
        }
        e.put_vtable(vtable, &table);
        let object = e.mem.alloc(0x400);
        e.mem.set_u32(object, vtable);
        object
    }

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    #[test]
    fn the_node_walk_hands_physics_objects_to_the_gatherer_and_recurses() {
        Diff::new(entry!(0x00ca_1f00, bhkragdollpenetrationutil_service::the_node_walk_hands_physics_objects_to_the_gatherer_and_recurses(Ptr, u32, u32, u32))).goes_by_address(&[0x00ca_11e0, 0x00ca_1f00]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).goes_by_address(&[0x0065_3290])
.setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);

        install_heap(e);
        let owner = e.mem.alloc(0x20);
        let casted = e.mem.alloc(0x20);
        let holder = e.mem.alloc(0x20);
        let hk_object = e.mem.alloc(0x20);
        let body = object_with_slots(e, 0x0300_0000, &[(0x94, 0x0900_0600)]);
        e.mem.set_u32(body + 8, hk_object);
        e.register(0x0900_0600, |_, _| ret(1));
        e.mem.set_u32(casted + 0x10, holder);
        let node = e.mem.alloc(0x40);
        e.mem.set_u32(node + 0x1c, owner);
        let child = e.mem.alloc(0x40);
        let children = e.mem.alloc(4);
        e.mem.set_u32(children, child);
        let as_node = e.mem.alloc(0x100);
        e.mem.set_u16(as_node + 0xa6, 1);
        e.mem.set_u32(as_node + 0xa0, children);
        e.register_double(DYNAMIC_CAST, move |_, a| {
            let (object, kind) = (a[0], a[1]);
            if object == owner && kind == NODE_OWNER_TYPE {
                ret(casted)
            } else if object == holder && kind == NODE_BODY_TYPE {
                ret(body)
            } else if object == node && kind == NODE_CAST_TYPE {
                ret(as_node)
            } else {
                ret(0)
            }
        });
        e.register_double(GET_PROPERTY, |e, a| {
            e.mem.set_u32(a[0], 0);
            e.mem.set_u32(a[0] + 4, 0);
            ret(a[0])
        });
        let list_a = e.mem.alloc(12);
        let list_b = e.mem.alloc(12);
        e.mem.set_u32(list_a + 8, 0x8000_0000);
        e.mem.set_u32(list_b + 8, 0x8000_0000);

args![0x1234u32+case.word(0), node, list_a, list_b].to_vec()
}).run().assert_same();
    }
}
mod bhkrigidbodyt_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::rigid_body_serialization::bhkrigidbodyt_service;
    const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

    const BASE_REF_CONSTRUCT: u32 = 0x00a5_d3a0;

    #[test]
    fn allocates_an_aligned_block_and_constructs_it() {
        Diff::new(entry!(0x00cb_39d0, bhkrigidbodyt_service::allocates_an_aligned_block_and_constructs_it() -> Ptr)).goes_by_address(&[0x00cb_3860]).max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);


        e.register(BASE_REF_CONSTRUCT, |_, _| Ret::default());
        let area = e.mem.alloc(0x200);
        let aligned = ((area + 0xf) & !0xf)+case.word(0);
        e.register_double(MEMORY_ALLOCATE, move |_, _| (aligned + 5).into_ret());
args![].to_vec()
}).run().assert_same();
    }
}
mod bhkserializable_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::rigid_body_serialization::bhkserializable_state;
    use engine_typed::havok::HAVOK;
    const NI_STREAM_OBJECT: u32 = 0x00a8_9af0;

    const WRITE_FILE: u32 = 0x7000_1004;

    fn object(e: &mut Engine) -> u32 {
        e.put_vtable(
            OBJECT_VTABLE,
            &(0..0x30)
                .map(|slot| match slot * 4 {
                    0x8c => SET_HK_OBJECT_SLOT,
                    0x94 => GET_WORLD_SLOT,
                    0xa0 => REMOVE_SLOT,
                    0xa4 => POST_INIT_SLOT,
                    0xa8 => CINFO_SIZE_SLOT,
                    0xac => LOAD_CINFO_SLOT,
                    0xb0 => SET_CINFO_SLOT,
                    0xb4 => CREATE_CINFO_SLOT,
                    _ => 0,
                })
                .collect::<Vec<u32>>(),
        );
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, OBJECT_VTABLE);
        this
    }

    fn virtual_doubles(e: &mut Engine, cinfo: u32, size: u32) {
        e.register_double(CREATE_CINFO_SLOT, move |e, a| {
            e.mem.set_u8(a[1], 1);
            cinfo.into_ret()
        });
        e.register_double(CINFO_SIZE_SLOT, move |_, _| size.into_ret());
        for slot in [
            SET_HK_OBJECT_SLOT,
            REMOVE_SLOT,
            POST_INIT_SLOT,
            LOAD_CINFO_SLOT,
            SET_CINFO_SLOT,
        ] {
            e.register(slot, |_, _| Ret::default());
        }
    }

    const CINFO_SIZE_SLOT: u32 = 0x7000_00a8;

    const CREATE_CINFO_SLOT: u32 = 0x7000_00b4;

    const GET_WORLD_SLOT: u32 = 0x7000_0094;

    const LOAD_CINFO_SLOT: u32 = 0x7000_00ac;

    const OBJECT_VTABLE: u32 = 0x7001_1000;

    const POST_INIT_SLOT: u32 = 0x7000_00a4;

    const REMOVE_SLOT: u32 = 0x7000_00a0;

    const SET_CINFO_SLOT: u32 = 0x7000_00b0;

    const SET_HK_OBJECT_SLOT: u32 = 0x7000_008c;

    #[test]
    fn bhk_serializable_save_binary() {
        Diff::new(entry!(
            0x00c8_7850,
            bhkserializable_state::bhk_serializable_save_binary(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(NI_STREAM_OBJECT, |_, _| Ret::default());
            virtual_doubles(e, 0x5000, 0x30);
            e.register_double(WRITE_FILE, |e, a| {
                assert_eq!(e.mem.u32(a[3]), 1);
                0x30u32.into_ret()
            });
            let this = object(e);
            let file = e.mem.alloc(0x10);
            e.mem.set_u32(file + 4, 8 + case.word(0));
            e.mem.set_u32(file + 0xc, WRITE_FILE);
            let stream = e.mem.alloc(0x260);
            e.mem.set_u32(stream + 0x250, file);
            args![this, stream].to_vec()
        })
        .goes_by_address(&[0x00a8_9af0])
        .run()
        .assert_same();
    }
}
