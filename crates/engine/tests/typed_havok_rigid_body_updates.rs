//! Differential fixtures for Havok rigid body updates.
use engine as _;
mod bhkrigidbody_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::rigid_body_updates::bhkrigidbody_dispatch;
    use engine_typed::havok::rigid_body_updates::BhkRigidBody;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const HK_UFLOAT8_ASSIGN: u32 = 0x00ca_9360;

    const QUANTISED_FLOAT_TABLE: u32 = 0x010c_7948;

    const RIGID_BODY_GET_MOTION: u32 = 0x00ca_86c0;

    fn fill_table(e: &mut Engine) {
        for index in 0..256u32 {
            e.mem
                .set_f32(QUANTISED_FLOAT_TABLE + 4 * index, index as f32 * 0.5);
        }
    }

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    fn rigid_body(e: &mut Engine, slots: &[(u32, u32)]) -> (Ptr<BhkRigidBody>, u32) {
        let body = Ptr::new(object(e, slots));
        let hk = e.mem.alloc(0x400);
        e.set(body, BhkRigidBody::phkObject, Ptr::new(hk));
        (body, hk)
    }

    fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (offset, target) in slots {
            e.mem.set_u32(table + offset, *target);
        }
        let object = e.mem.alloc(0x400);
        e.mem.set_u32(object, table);
        object
    }

    const NI_GET_VIEWER_STRING_TEXT: u32 = 0x00a7_d5e0;

    const STRINGS_GROW: u32 = 0x0096_ad30;

    const STRINGS_SET_AT: u32 = 0x0096_ae90;

    const VIEWER_STRINGS_ADD: u32 = 0x0096_a610;

    #[test]
    fn bhk_rigid_body_get_max_angular_velocity() {
        Diff::new(entry!(
            0x00c8_cd20,
            bhkrigidbody_dispatch::bhk_rigid_body_get_max_angular_velocity(
                Ptr<BhkRigidBody>,
            ) -> f32
        ))
        .goes_by_address(&[0x00ca_86c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            fill_table(e);
            let (body, hk) = rigid_body(e, &[]);
            e.mem.set_u8(hk + 0x19d, 10);
            e.register(RIGID_BODY_GET_MOTION, |_, _| ret(0));
            e.register_double(HK_UFLOAT8_ASSIGN, |e, a| {
                assert_eq!(e.mem.f32(a[1]), 5.0, "the table value of index 10");
                e.mem.set_u8(a[0], 7);
                Ret::default()
            });
            args![if case.word(0) == 0 { body } else { Ptr::NULL }].to_vec()
        })
        .goes_by_address(&[0x00ca_9360])
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_rigid_body_add_motion_type() {
        Diff::new(entry!(
            0x00c8_ee20,
            bhkrigidbody_dispatch::bhk_rigid_body_add_motion_type(Ptr, i32)
        ))
        .family(&HAVOK)
        .max_calls(2000)
        .float_sweep(24)
        .inputs(&[engine_core::typed::diff::Input::Of(&[
            0,
            1,
            2,
            3,
            4,
            5,
            6,
            7,
            u32::MAX,
        ])])
        .setup(|e, c| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let handles = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&handles);
            e.register_double(VIEWER_STRINGS_ADD, move |e, a| {
                sink.borrow_mut().push((a[0], e.mem.u32(a[1])));
                Ret::default()
            });
            e.register(NI_GET_VIEWER_STRING_TEXT, |_, a| {
                ret(0x1000 + (a[1] & 0xfff))
            });
            let sets = Rc::new(RefCell::new(Vec::new()));
            let sink = Rc::clone(&sets);
            e.register_double(STRINGS_SET_AT, move |e, a| {
                sink.borrow_mut().push((a[0], a[1], e.mem.u32(a[2])));
                Ret::default()
            });
            e.register(STRINGS_GROW, |_, _| Ret::default());
            let strings = e.mem.alloc(0x20);
            e.mem.set_u16(strings + 0xe, 4);

            args![strings, c.word(0)].to_vec()
        })
        .goes_by_address(&[0x0096_ae90, 0x0096_a610])
        .goes_by_address(&[0x0096_ad30])
        .run()
        .assert_same();
    }
}
mod bhkrigidbody_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::rigid_body_updates::bhkrigidbody_link;
    use engine_typed::havok::rigid_body_updates::BhkRigidBody;
    use engine_typed::havok::HAVOK;
    const EMPTY_LOCK: u32 = 0x00a2_9680;

    const RIGID_BODY_SET_MOTION_TYPE: u32 = 0x00ca_8420;

    const SCOPE_WORD: u32 = 0x2b4;

    fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (offset, target) in slots {
            e.mem.set_u32(table + offset, *target);
        }
        let object = e.mem.alloc(0x400);
        e.mem.set_u32(object, table);
        object
    }

    fn quiet_lock(e: &mut Engine) {
        e.register(EMPTY_LOCK, |_, _| Ret::default());
    }

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    fn rigid_body(e: &mut Engine, slots: &[(u32, u32)]) -> (Ptr<BhkRigidBody>, u32) {
        let body = Ptr::new(object(e, slots));
        let hk = e.mem.alloc(0x400);
        e.set(body, BhkRigidBody::phkObject, Ptr::new(hk));
        (body, hk)
    }

    const FIX_LAYER: u32 = 0x0062_6cb0;

    const GET_DYNAMIC_MASS: u32 = 0x0062_ab20;

    fn float_ret(value: f32) -> Ret {
        Ret {
            st0: f64::from(value),
            ..Ret::default()
        }
    }

    const CLONE_LOCK: u32 = 0x00c8_76f0;

    const CLONE_UNLOCK: u32 = 0x00c8_7700;

    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;

    const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;

    const RIGID_BODY_COUNT: u32 = 0x0126_81bc;

    const WORLD_OBJECT_COPY_MEMBERS: u32 = 0x00c8_5900;

    #[test]
    fn bhk_rigid_body_set_motion_type() {
        Diff::new(entry!(
            0x00c8_dd10,
            bhkrigidbody_link::bhk_rigid_body_set_motion_type(Ptr<BhkRigidBody>, i32) -> bool
        ))
        .family_with_doubles(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            quiet_lock(e);
            e.register(RIGID_BODY_SET_MOTION_TYPE, |_, _| Ret::default());
            e.register(FIX_LAYER, |_, _| Ret::default());
            e.register_double(GET_DYNAMIC_MASS, |_, _| float_ret(0.0));
            let (body, hk) = rigid_body(e, &[]);

            e.mem.set_u32(hk + 0x2c, 0x0300 | 8);
            e.mem.set_u8(hk + 0xe8, 4);

            args![body, 2i32 + case.word(0) as i32].to_vec()
        })
        .goes_by_address(&[0x0062_ab20])
        .goes_by_address(&[0x00a2_9680])
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_rigid_body_create_clone() {
        Diff::new(entry!(
            0x00c8_f400,
            bhkrigidbody_link::bhk_rigid_body_create_clone(Ptr<BhkRigidBody>, Ptr) -> u32
        ))
        .goes_by_address(&[0x00c8_76f0, 0x00c8_7c30, 0x00c8_f2a0, 0x00c8_7700])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            quiet_lock(e);
            let cinfo = e.mem.alloc(0xe0);
            e.register_double(0x0900_00b4, move |_, _| ret(cinfo));
            e.register(0x0900_00fc, |_, _| Ret::default());
            let (this, this_hk) = rigid_body(e, &[(0xb4, 0x0900_00b4), (0xfc, 0x0900_00fc)]);
            e.mem.set_u32(this_hk + 0x210, 0x77 + case.word(0));
            let block = e.mem.alloc(0x40);
            e.register_double(HEAP_ALLOCATE, move |_, _| ret(block));
            e.register(REF_OBJECT_CONSTRUCT, |_, _| Ret::default());
            e.register(WORLD_OBJECT_COPY_MEMBERS, |_, _| Ret::default());
            let scope = e.tls() + SCOPE_WORD;
            e.mem.set_u32(scope, 0x55);
            for address in [CLONE_LOCK, CLONE_UNLOCK] {
                e.register_double(address, move |e, _| {
                    assert_eq!(e.mem.u32(scope), 0x10);
                    Ret::default()
                });
            }
            let context = e.mem.alloc(0x20);
            e.mem.set_f32(context + 0x10, 1.0);
            e.set_global(RIGID_BODY_COUNT, 0u32);

            args![this, context].to_vec()
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
    }
}
mod bhkrigidbody_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::rigid_body_updates::bhkrigidbody_object;
    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    const ENTITY_COUNT: u32 = 0x0126_81fc;

    const HEAP_ALLOCATE: u32 = 0x00aa_13e0;

    const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;

    const RIGID_BODY_COUNT: u32 = 0x0126_81bc;

    const SERIALIZABLE_COUNT: u32 = 0x0126_810c;

    #[test]
    fn constructs_an_empty_rigid_body() {
        Diff::new(
            entry!(0x00c8_ed70, bhkrigidbody_object::constructs_an_empty_rigid_body() -> u32),
        )
        .goes_by_address(&[0x00c8_7c30])
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let block = e.mem.alloc(0x1c);
            for offset in [0xc, 0x10, 0x14, 0x18] {
                e.mem.set_u32(block + offset, 0xdead);
            }
            e.register_double(HEAP_ALLOCATE, move |_, _| ret(block));
            e.register(REF_OBJECT_CONSTRUCT, |_, _| Ret::default());
            e.set_global(SERIALIZABLE_COUNT, 5u32);
            e.set_global(ENTITY_COUNT, 6u32);
            e.set_global(RIGID_BODY_COUNT, 7u32 + case.word(0));

            args![].to_vec()
        })
        .goes_by_address(&[0x00aa_13e0])
        .run()
        .assert_same();
    }
}
mod bhkrigidbody_query {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::rigid_body_updates::bhkrigidbody_query;
    use engine_typed::havok::rigid_body_updates::BhkRigidBodyCinfo;
    use engine_typed::havok::HAVOK;
    #[test]
    fn bhk_rigid_body_cinfo_get_quality_type_string() {
        Diff::new(entry!(
            0x00c8_d4a0,
            bhkrigidbody_query::bhk_rigid_body_cinfo_get_quality_type_string(
                Ptr<BhkRigidBodyCinfo>,
            ) -> u32
        ))
        .family(&HAVOK)
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9,
        ])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let cinfo = e.new_object::<BhkRigidBodyCinfo>();
            let (quality, _expected) = [
                (0xffu8, 0x0104_8858u32),
                (0, 0x010c_6084),
                (1, 0x010c_6078),
                (2, 0x0102_9400),
                (3, 0),
                (4, 0x0109_25bc),
                (5, 0x010c_606c),
                (6, 0x010c_6064),
                (7, 0x010c_605c),
                (8, 0),
            ][case.word(0) as usize];
            e.mem.set_u8(cinfo.addr() + 0xd7, quality);
            args![cinfo].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkrigidbody_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_core::types::BSSimpleList;
    use engine_typed::havok::rigid_body_updates::bhkrigidbody_service;
    use engine_typed::havok::rigid_body_updates::BhkRigidBody;
    use std::cell::RefCell;
    use std::rc::Rc;
    const GET_MAX_LINEAR_VELOCITY: u32 = 0x0057_7b50;

    const QUANTISED_FLOAT_TABLE: u32 = 0x010c_7948;

    const RIGID_BODY_GET_MOTION: u32 = 0x00ca_86c0;

    fn fill_table(e: &mut Engine) {
        for index in 0..256u32 {
            e.mem
                .set_f32(QUANTISED_FLOAT_TABLE + 4 * index, index as f32 * 0.5);
        }
    }

    fn float_ret(value: f32) -> Ret {
        Ret {
            st0: f64::from(value),
            ..Ret::default()
        }
    }

    fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x100);
        for (offset, target) in slots {
            e.mem.set_u32(table + offset, *target);
        }
        let object = e.mem.alloc(0x400);
        e.mem.set_u32(object, table);
        object
    }

    fn ret(value: u32) -> Ret {
        Ret {
            eax: value,
            ..Ret::default()
        }
    }

    fn rigid_body(e: &mut Engine, slots: &[(u32, u32)]) -> (Ptr<BhkRigidBody>, u32) {
        let body = Ptr::new(object(e, slots));
        let hk = e.mem.alloc(0x400);
        e.set(body, BhkRigidBody::phkObject, Ptr::new(hk));
        (body, hk)
    }

    fn set_vector(e: &mut Engine, address: u32, vector: [f32; 4]) {
        for (lane, value) in vector.into_iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, value);
        }
    }

    fn vector(e: &Engine, address: u32) -> [f32; 4] {
        [0, 4, 8, 12].map(|lane| e.mem.f32(address + lane))
    }

    const CONSTRAINT_RTTI: u32 = 0x0126_818c;

    const EMPTY_LOCK: u32 = 0x00a2_9680;

    const VSLOT_ADD: u32 = 0x9c;

    const VSLOT_CREATE_CLONE: u32 = 0x48;

    const VSLOT_GET_RTTI: u32 = 0x08;

    const VSLOT_REMOVE: u32 = 0xa0;

    const WORLD_OBJECT_ADD: u32 = 0x00c8_5810;

    const WORLD_OBJECT_GET_PROPERTY: u32 = 0x00c8_5ef0;

    const ITEM_REMOVE: u32 = 0x0900_00a0;

    fn constraint(e: &mut Engine) -> u32 {
        item_of(e, CONSTRAINT_RTTI)
    }

    fn install_property(e: &mut Engine, property: bool, record: u32) {
        let property_object = object(e, &[(0x3c, 0x0900_003c)]);
        e.register_double(0x0900_003c, move |_, _| ret(record));
        e.register_double(WORLD_OBJECT_GET_PROPERTY, move |e, a| {
            e.mem
                .set_u32(a[0], if property { property_object } else { 0 });
            ret(a[0])
        });
    }

    fn quiet_lock(e: &mut Engine) {
        e.register(EMPTY_LOCK, |_, _| Ret::default());
    }

    fn set_items(e: &mut Engine, body: Ptr<BhkRigidBody>, items: &[u32]) {
        let mut node = body.at(BhkRigidBody::ActionConstraint);
        for (index, item) in items.iter().enumerate() {
            e.set(node, BSSimpleList::m_item, *item);
            if index + 1 < items.len() {
                let next = e.new_object::<BSSimpleList>();
                e.set(node, BSSimpleList::m_pkNext, next.addr());
                node = next;
            }
        }
    }

    fn item_of(e: &mut Engine, rtti: u32) -> u32 {
        e.register(GET_RTTI_DOUBLE, |e, a| ret(e.mem.u32(a[0] + 0x20)));
        for double in [ITEM_ADD, ITEM_REMOVE, ITEM_DESTROY, ITEM_CLONE] {
            e.register(double, |_, _| Ret::default());
        }
        let item = object(
            e,
            &[
                (VSLOT_GET_RTTI, GET_RTTI_DOUBLE),
                (VSLOT_ADD, ITEM_ADD),
                (VSLOT_REMOVE, ITEM_REMOVE),
                (4, ITEM_DESTROY),
                (VSLOT_CREATE_CLONE, ITEM_CLONE),
            ],
        );
        e.mem.set_u32(item + 0x20, rtti);
        item
    }

    const GET_RTTI_DOUBLE: u32 = 0x0900_0008;

    const ITEM_ADD: u32 = 0x0900_009c;

    const ITEM_CLONE: u32 = 0x0900_0048;

    const ITEM_DESTROY: u32 = 0x0900_0004;

    const ANGLE_THRESHOLD: u32 = 0x0101_6978;

    const HALF_VECTOR: u32 = 0x010c_71e0;

    const ONES_VECTOR: u32 = 0x010e_c7f0;

    const QUATERNION_GET_ANGLE: u32 = 0x00c7_4c20;

    const QUATERNION_GET_AXIS: u32 = 0x00c7_4c90;

    const QUATERNION_NORMALIZE: u32 = 0x0056_11c0;

    const QUATERNION_SET_MUL: u32 = 0x00c6_6320;

    const RIGID_BODY_SET_ANGULAR_VELOCITY: u32 = 0x0056_1800;

    const RIGID_BODY_SET_LINEAR_VELOCITY: u32 = 0x0056_16d0;

    const WORLD_OBJECT_GET_WORLD: u32 = 0x00c8_7a40;

    fn follow_fixture(e: &mut Engine) -> (Ptr<BhkRigidBody>, VectorLog, VectorLog) {
        fill_table(e);
        quiet_lock(e);
        set_vector(e, ONES_VECTOR, [1.0; 4]);
        set_vector(e, HALF_VECTOR, [-0.5; 4]);
        e.set_global(ANGLE_THRESHOLD, 0.001f64);
        e.register(0x0900_00ec, |e, a| {
            set_vector(e, a[1], [0.0; 4]);
            ret(a[1])
        });
        e.register(0x0900_00d8, |e, a| {
            set_vector(e, a[1], [0.0, 0.0, 0.0, 1.0]);
            ret(a[1])
        });
        let (body, hk) = rigid_body(
            e,
            &[
                (0xec, 0x0900_00ec),
                (0xf0, 0x0900_00ec),
                (0xd8, 0x0900_00d8),
            ],
        );
        let motion = e.mem.alloc(0x100);
        e.mem.set_u8(motion + 0xbd, 3);
        e.register_double(RIGID_BODY_GET_MOTION, move |_, _| ret(motion));
        e.register(QUATERNION_SET_MUL, |e, a| {
            set_vector(e, a[0], [0.0, 0.0, 0.0, 1.0]);
            Ret::default()
        });
        e.register(QUATERNION_NORMALIZE, |_, _| Ret::default());
        e.register(QUATERNION_GET_ANGLE, |_, _| float_ret(0.0));
        e.register(QUATERNION_GET_AXIS, |_, _| Ret::default());
        e.register(GET_MAX_LINEAR_VELOCITY, |_, _| float_ret(100.0));
        e.register(WORLD_OBJECT_GET_WORLD, |_, _| ret(0));
        let linear = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&linear);
        e.register_double(RIGID_BODY_SET_LINEAR_VELOCITY, move |e, a| {
            assert_eq!(a[0], hk);
            sink.borrow_mut().push(vector(e, a[1]));
            Ret::default()
        });
        let angular = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&angular);
        e.register_double(RIGID_BODY_SET_ANGULAR_VELOCITY, move |e, a| {
            sink.borrow_mut().push(vector(e, a[1]));
            Ret::default()
        });
        (body, linear, angular)
    }

    type VectorLog = Rc<RefCell<Vec<[f32; 4]>>>;

    #[test]
    fn bhk_rigid_body_force_add() {
        Diff::new(entry!(
            0x00c8_dcb0,
            bhkrigidbody_service::bhk_rigid_body_force_add(Ptr<BhkRigidBody>, u32) -> bool
        ))
        .goes_by_address(&[0x00c8_5ef0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (body, _) = rigid_body(e, &[]);
            let item = constraint(e);
            set_items(e, body, &[item]);
            let record = e.mem.alloc(0x40);
            install_property(e, true, record);
            e.register(WORLD_OBJECT_ADD, |_, _| ret(0));

            args![body, 0x7777u32 + case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00c8_5810])
        .run()
        .assert_same();
    }

    #[test]
    fn blends_the_velocity_towards_the_target() {
        Diff::new(entry!(
            0x00c8_de20,
            bhkrigidbody_service::blends_the_velocity_towards_the_target(
                Ptr<BhkRigidBody>,
                Ptr,
                Ptr,
                f32,
                f32,
            )
        ))
        .goes_by_address(&[
            0x00c6_6320,
            0x0056_11c0,
            0x00c7_4c20,
            0x00c8_cd20,
            0x00c8_7a40,
            0x0056_16d0,
            0x0056_1800,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (body, _linear, _angular) = follow_fixture(e);
            let position = e.mem.alloc(0x10);
            set_vector(e, position, [2.0, 0.0, 0.0, 0.0]);
            let rotation = e.mem.alloc(0x10);
            set_vector(e, rotation, [0.0, 0.0, 0.0, 1.0]);
            args![
                body,
                position,
                rotation,
                10.0f32,
                0.5f32 + case.word(0) as f32
            ]
            .to_vec()
        })
        .goes_by_address(&[0x0057_7b50, 0x00a2_9680])
        .run()
        .assert_same();
    }
}
