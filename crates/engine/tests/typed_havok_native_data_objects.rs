//! Differential fixtures for Havok native data objects.
use engine as _;
mod hkdataobjectnative_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::native_data_objects::hkdataobjectnative_dispatch;
    use engine_typed::havok::native_data_objects::HkDataClassNative;
    const CLASS_GET_NAME: u32 = 0x00d4_6d40;

    const CLASS_HAS_VTABLE: u32 = 0x00d4_70f0;

    const ERROR_OBJECT: u32 = 0x0126_8360;

    const STREAM_CONSTRUCT: u32 = 0x00cb_1600;

    const STREAM_DESTRUCT: u32 = 0x00cc_00e0;

    const STREAM_WRITE_POINTER: u32 = 0x00cc_0120;

    const STREAM_WRITE_TEXT: u32 = 0x00cc_01c0;

    const OTHER_SLOT_DOUBLE: u32 = 0x0910_0007;

    const SLOT_DOUBLE: u32 = 0x0910_0006;

    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    fn install_class_names(e: &mut Engine) {
        e.register(CLASS_GET_NAME, |_, a| answer(a[0] + 0x5000));
    }

    fn install_has_vtable(e: &mut Engine, with_vtable: &'static [u32]) {
        e.register_double(CLASS_HAS_VTABLE, move |e, a| {
            e.mem.set_u8(a[1], u8::from(with_vtable.contains(&a[0])));
            answer(a[1])
        });
    }

    fn install_reporting(e: &mut Engine) -> u32 {
        stub(e, STREAM_CONSTRUCT, 0);
        e.register(STREAM_WRITE_TEXT, |_, a| answer(a[0]));
        e.register(STREAM_WRITE_POINTER, |_, a| answer(a[0]));
        stub(e, STREAM_DESTRUCT, 0);
        let error_object = object_with(e, &[(0xc, REPORT_DOUBLE)]);
        e.mem.set_u32(ERROR_OBJECT, error_object);
        stub(e, REPORT_DOUBLE, 0);
        error_object
    }

    fn object_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }

    const REPORT_DOUBLE: u32 = 0x0910_0004;

    fn stub(e: &mut Engine, address: u32, eax: u32) {
        e.register_double(address, move |_, _| answer(eax));
    }

    const FIND_CLASS_DOUBLE: u32 = 0x0910_0005;

    const MEMBER_GET_ARRAY_SIZE: u32 = 0x00d8_6940;

    const TYPE_FROM_MEMBER_TYPE: u32 = 0x00dc_1c50;

    fn class_native(e: &mut Engine, hk_class: u32, world: u32) -> u32 {
        let class = e.mem.alloc(0x14);
        e.mem.set_u32(class + 0xc, hk_class);
        e.mem.set_u32(class + 0x10, world);
        class
    }

    fn finding_world(e: &mut Engine) -> u32 {
        e.register(FIND_CLASS_DOUBLE, |_, a| answer(a[1] + 0x100));
        object_with(e, &[(0x24, FIND_CLASS_DOUBLE)])
    }

    fn member_record(e: &mut Engine, name: u32, member_type: u8, subtype: u8, flags: u16) -> u32 {
        let member = e.mem.alloc(0x20);
        e.mem.set_u32(member, name);
        e.mem.set_u8(member + 0xc, member_type);
        e.mem.set_u8(member + 0xd, subtype);
        e.mem.set_u16(member + 0x10, flags);
        member
    }

    #[test]
    fn get_variant_with_most_derived_class() {
        Diff::new(entry!(0x00db_b140, hkdataobjectnative_dispatch::get_variant_with_most_derived_class(u32, u32, u32, u32) -> u64))

            .goes_by_address(&[0x00d4_70f0,0x00d4_6d40,0x00cb_1600,0x00cc_00e0]).allow_nan_payloads()
            .max_calls(2000)
            .float_sweep(24)
            .inputs(&[engine_core::typed::diff::Input::Of(&[0x7000,0x7001])]).setup(|e, c| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                let _error_object = install_reporting(e);
                install_class_names(e);
                install_has_vtable(e, &[0x2000]);
                let instance_registry = object_with(e, &[(0x10, SLOT_DOUBLE)]);
                let name_registry = object_with(e, &[(0x10, OTHER_SLOT_DOUBLE)]);

                e.register(SLOT_DOUBLE, |_, a| {
                    answer(if a[1] == 0x7001 { 0 } else { 0x3000 })
                });
                e.register(OTHER_SLOT_DOUBLE, |_, a| {
                    answer(if a[1] == 0x8000 { 0x4000 } else { 0 })
                });
                let _pair = |object: u32, class: u32| u64::from(class) << 32 | u64::from(object);
                args![c.word(0),0x2000u32,instance_registry,name_registry].to_vec()
            })
            .goes_by_address(&[0x00cc_01c0, 0x00cc_0120])
            .run()
            .assert_same();
    }

    #[test]
    fn hk_data_class_native_fill_member_info() {
        Diff::new(entry!(
            0x00db_be80,
            hkdataobjectnative_dispatch::hk_data_class_native_fill_member_info(
                Ptr<HkDataClassNative>,
                u32,
                u32,
            ) -> u32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_class_names(e);
            let world = finding_world(e);
            let this = class_native(e, 0x6000, world);
            e.register(MEMBER_GET_ARRAY_SIZE, |_, _| answer(3));
            e.register(TYPE_FROM_MEMBER_TYPE, |_, _| answer(0x77));
            let out = e.mem.alloc(0x14);

            let flagged = member_record(e, 0x9100, 4 + case.word(0) as u8, 0, 0x400);
            for offset in [8, 0xc, 0x10] {
                e.mem.set_u32(out + offset, 0xffff);
            }
            args![this, flagged, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkdataobjectnative_native_data {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::native_data_objects::hkdataobjectnative_native_data;
    use engine_typed::havok::native_data_objects::HkDataArrayNative;
    use engine_typed::havok::native_data_objects::HkDataObjectNative;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hk_data_array_native_as_int() {
        Diff::new(entry!(
            0x00db_bcf0,
            hkdataobjectnative_native_data::hk_data_array_native_as_int(
                Ptr<HkDataArrayNative>,
                u32,
            ) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let data = e.mem.alloc(8);
            e.mem.set_u32(data, 0x8765_fff0);
            let array = e.mem.alloc(0x2c);
            e.mem.set_u32(array + 16, data);
            e.mem.set_u32(array + 20, 1);
            e.mem.set_u32(array + 24, 4);
            e.mem.set_u32(array + 28, 3 - case.word(0));
            args![array, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_object_native_as_string() {
        Diff::new(entry!(
            0x00db_c310,
            hkdataobjectnative_native_data::hk_data_object_native_as_string(
                Ptr<HkDataObjectNative>,
                u32,
            ) -> u32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let this = e.mem.alloc(0x18);
            e.mem.set_u32(this + 0xc, 0x7000);
            e.mem.set_u32(this + 0x10, 0x6000);
            let member = e.mem.alloc(32);
            e.mem.set_u32(member, 0x9100);
            e.mem.set_u8(member + 12, 29);
            let cell = e.mem.alloc(8);
            e.mem.set_u32(cell, 0x9001);
            e.register_double(0x00d8_71a0, |e, a| {
                e.mem.set_u32(a[0], a[2]);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(0x00d8_7370, move |_, _| Ret {
                eax: member,
                ..Ret::default()
            });
            e.register_double(0x00d8_7220, move |_, _| Ret {
                eax: cell,
                ..Ret::default()
            });
            args![this, 0x1234u32 + 4 * case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00d8_71a0, 0x00d8_7370, 0x00d8_7220])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_object_native_as_int() {
        Diff::new(entry!(
            0x00db_c370,
            hkdataobjectnative_native_data::hk_data_object_native_as_int(
                Ptr<HkDataObjectNative>,
                u32,
            ) -> u64
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let this = e.mem.alloc(0x18);
            e.mem.set_u32(this + 0xc, 0x7000);
            e.mem.set_u32(this + 0x10, 0x6000);
            let member = e.mem.alloc(32);
            e.mem.set_u32(member, 0x9100);
            e.mem.set_u8(member + 12, 7);
            let cell = e.mem.alloc(8);
            e.mem.set_u32(cell, 0x8765_fff0);
            e.register_double(0x00d8_71a0, |e, a| {
                e.mem.set_u32(a[0], a[2]);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(0x00d8_7370, move |_, _| Ret {
                eax: member,
                ..Ret::default()
            });
            e.register_double(0x00d8_7270, move |_, _| Ret {
                eax: cell,
                ..Ret::default()
            });
            args![this, 0x1234u32 + 4 * case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00d8_71a0, 0x00d8_7370, 0x00d8_7270])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_object_native_as_real() {
        Diff::new(entry!(
            0x00db_c5c0,
            hkdataobjectnative_native_data::hk_data_object_native_as_real(
                Ptr<HkDataObjectNative>,
                u32,
            ) -> f32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let this = e.mem.alloc(0x18);
            e.mem.set_u32(this + 0xc, 0x7000);
            e.mem.set_u32(this + 0x10, 0x6000);
            let member = e.mem.alloc(32);
            e.mem.set_u32(member, 0x9100);
            e.mem.set_u8(member + 12, 11);
            let cell = e.mem.alloc(8);
            e.mem.set_u32(cell, 1.5f32.to_bits());
            e.register_double(0x00d8_71a0, |e, a| {
                e.mem.set_u32(a[0], a[2]);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(0x00d8_7370, move |_, _| Ret {
                eax: member,
                ..Ret::default()
            });
            e.register_double(0x00d8_7250, move |_, _| Ret {
                eax: cell,
                ..Ret::default()
            });
            args![this, 0x1234u32 + 4 * case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00d8_71a0, 0x00d8_7370, 0x00d8_7250])
        .run()
        .assert_same();
    }
}
mod hkdataobjectnative_query {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::native_data_objects::hkdataobjectnative_query;
    use engine_typed::havok::native_data_objects::HkDataArrayNative;
    use engine_typed::havok::native_data_objects::HkDataWorldNative;
    const TYPE_FROM_MEMBER_TYPE: u32 = 0x00dc_1c50;

    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    #[test]
    fn hk_data_array_native_constructor() {
        Diff::new(entry!(
            0x00db_bb90,
            hkdataobjectnative_query::hk_data_array_native_constructor(
                Ptr<HkDataArrayNative>,
                Ptr<HkDataWorldNative>,
                Ptr,
                u32,
                u32,
                u32,
                Ptr,
                u32,
            )
                -> Ptr<HkDataArrayNative>
        ))
        .goes_by_address(&[0x00dc_1c50])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let world = e.mem.alloc(0x28);
            e.register(TYPE_FROM_MEMBER_TYPE, |e, a| answer(e.mem.u32(a[2])));
            let class = e.mem.alloc(4);
            let this = e.mem.alloc(0x2c);
            let (code, _element_type) = [
                (0x30u32, 0x20u32),
                (0x11, 1),
                (0x10, 0x10),
                (0xffff_fff0, 0x10),
            ][0];
            e.mem.set_u32(class, code);
            e.mem.set_u32(this + 6, 0x1_0001);
            args![
                this,
                world,
                0x7000u32,
                5u32,
                12u32 + case.word(0),
                0x19u32,
                class,
                3u32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkdataobjectnative_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::native_data_objects::hkdataobjectnative_service;
    use engine_typed::havok::native_data_objects::HkDataWorldNative;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CLASS_ACCESSOR_COPY: u32 = 0x00d8_73d0;

    const ERROR_OBJECT: u32 = 0x0126_8360;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const STREAM_CONSTRUCT: u32 = 0x00cb_1600;

    const STREAM_DESTRUCT: u32 = 0x00cc_00e0;

    const STREAM_WRITE_POINTER: u32 = 0x00cc_0120;

    const STREAM_WRITE_TEXT: u32 = 0x00cc_01c0;

    const FIND_CLASS_DOUBLE: u32 = 0x0910_0005;

    fn install_allocator(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_DOUBLE);
        e.mem.set_u32(vtable + 8, FREE_SLOT_DOUBLE);
        e.mem.set_u32(vtable + 0x10, FREE_SIZED_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        stub(e, MEMORY_ROUTER, router);
        e.register(ALLOCATE_DOUBLE, |e, a| {
            answer(if a[1] == 0xdead { 0 } else { e.mem.alloc(a[1]) })
        });
        stub(e, FREE_SLOT_DOUBLE, 0);
        stub(e, FREE_SIZED_DOUBLE, 0);
        allocator
    }

    fn install_pair_copy(e: &mut Engine) -> PairLog {
        let log: PairLog = Rc::new(RefCell::new(Vec::new()));
        let pairs = Rc::clone(&log);
        e.register_double(CLASS_ACCESSOR_COPY, move |e, a| {
            let pair = (e.mem.u32(a[1]), e.mem.u32(a[1] + 4));
            pairs.borrow_mut().push(pair);
            e.mem.set_u32(a[0], pair.0);
            e.mem.set_u32(a[0] + 4, pair.1);
            answer(a[0])
        });
        log
    }

    fn install_reporting(e: &mut Engine) -> u32 {
        stub(e, STREAM_CONSTRUCT, 0);
        e.register(STREAM_WRITE_TEXT, |_, a| answer(a[0]));
        e.register(STREAM_WRITE_POINTER, |_, a| answer(a[0]));
        stub(e, STREAM_DESTRUCT, 0);
        let error_object = object_with(e, &[(0xc, REPORT_DOUBLE)]);
        e.mem.set_u32(ERROR_OBJECT, error_object);
        stub(e, REPORT_DOUBLE, 0);
        error_object
    }

    fn object_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }

    const ALLOCATE_DOUBLE: u32 = 0x0910_0001;

    const FREE_SIZED_DOUBLE: u32 = 0x0910_0003;

    const FREE_SLOT_DOUBLE: u32 = 0x0900_0011;

    type PairLog = Rc<RefCell<Vec<(u32, u32)>>>;

    const REPORT_DOUBLE: u32 = 0x0910_0004;

    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    fn stub(e: &mut Engine, address: u32, eax: u32) {
        e.register_double(address, move |_, _| answer(eax));
    }

    const CLASS_GET_NAME: u32 = 0x00d4_6d40;

    const CLASS_GET_OBJECT_SIZE: u32 = 0x00d4_70d0;

    const DATA_CLASS_GET_NAME: u32 = 0x00db_a680;

    const MEMORY_SET: u32 = 0x00cb_1280;

    const REGISTRY_SINGLETON: u32 = 0x0126_8b08;

    const FINISH_DOUBLE: u32 = 0x0910_0009;

    const OTHER_SLOT_DOUBLE: u32 = 0x0910_0007;

    const SLOT_DOUBLE: u32 = 0x0910_0006;

    fn install_class_names(e: &mut Engine) {
        e.register(CLASS_GET_NAME, |_, a| answer(a[0] + 0x5000));
    }

    #[test]
    fn hk_data_world_native_new_object() {
        Diff::new(entry!(
            0x00db_b680,
            hkdataobjectnative_service::hk_data_world_native_new_object(
                Ptr<HkDataWorldNative>,
                Ptr,
            ) -> u32
        ))
        .goes_by_address(&[0x00db_a680, 0x00d4_70d0, 0x00c8_5750, 0x00db_b260])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_allocator(e);
            install_reporting(e);
            install_class_names(e);
            let _pairs = install_pair_copy(e);
            e.register(DATA_CLASS_GET_NAME, |_, a| answer(a[0] + 0x100));
            stub(e, CLASS_GET_OBJECT_SIZE, 0x20);
            stub(e, MEMORY_SET, 0);
            stub(e, FINISH_DOUBLE, 0);

            let class_registry = object_with(e, &[(0x10, SLOT_DOUBLE)]);
            stub(e, SLOT_DOUBLE, 0x6000);
            let entry = e.mem.alloc(0x10);
            e.mem.set_u32(entry + 4, FINISH_DOUBLE);
            let vtable_registry = object_with(e, &[(0x1c, OTHER_SLOT_DOUBLE)]);
            stub(e, OTHER_SLOT_DOUBLE, entry);
            let singleton = object_with(e, &[(0xc, FIND_CLASS_DOUBLE)]);
            e.mem.set_u32(REGISTRY_SINGLETON, singleton);
            stub(e, FIND_CLASS_DOUBLE, vtable_registry);
            let world_find = 0x0910_000a;
            let world = object_with(e, &[(0x24, world_find)]);
            let registered = e.mem.alloc(0x20);
            e.mem.set_u32(registered + 0xc, 0x6500);
            stub(e, world_find, registered);
            e.mem.set_u32(world + 8, class_registry);
            args![world, 0x9000u32 + 4 * case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00cb_1280])
        .run()
        .assert_same();
    }
}
mod hkdataobjectnative_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::native_data_objects::hkdataobjectnative_state;
    use engine_typed::havok::native_data_objects::HkDataArrayNative;
    use engine_typed::havok::native_data_objects::HkDataClassNative;
    use engine_typed::havok::native_data_objects::HkDataObjectNative;
    fn object_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }

    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    const CLASS_GET_NAME: u32 = 0x00d4_6d40;

    const CLASS_HAS_VTABLE: u32 = 0x00d4_70f0;

    fn install_class_names(e: &mut Engine) {
        e.register(CLASS_GET_NAME, |_, a| answer(a[0] + 0x5000));
    }

    fn install_has_vtable(e: &mut Engine, with_vtable: &'static [u32]) {
        e.register_double(CLASS_HAS_VTABLE, move |e, a| {
            e.mem.set_u8(a[1], u8::from(with_vtable.contains(&a[0])));
            answer(a[1])
        });
    }

    const FIND_CLASS_DOUBLE: u32 = 0x0910_0005;

    fn class_native(e: &mut Engine, hk_class: u32, world: u32) -> u32 {
        let class = e.mem.alloc(0x14);
        e.mem.set_u32(class + 0xc, hk_class);
        e.mem.set_u32(class + 0x10, world);
        class
    }

    const CLASS_GET_PARENT: u32 = 0x00d4_6d50;

    fn finding_world(e: &mut Engine) -> u32 {
        e.register(FIND_CLASS_DOUBLE, |_, a| answer(a[1] + 0x100));
        object_with(e, &[(0x24, FIND_CLASS_DOUBLE)])
    }

    fn object_native(e: &mut Engine, object: u32, class: u32, world: u32) -> u32 {
        let this = e.mem.alloc(0x18);
        e.mem.set_u32(this + 0xc, object);
        e.mem.set_u32(this + 0x10, class);
        e.mem.set_u32(this + 0x14, world);
        this
    }

    #[allow(clippy::too_many_arguments)]
    fn array_native(
        e: &mut Engine,
        world: u32,
        data: u32,
        count: u32,
        stride: u32,
        member_type: u32,
        class: u32,
        tuple_size: u32,
    ) -> u32 {
        let this = e.mem.alloc(0x2c);
        for (offset, value) in [
            (0xc, world),
            (0x10, data),
            (0x14, count),
            (0x18, stride),
            (0x1c, member_type),
            (0x20, class),
            (0x28, tuple_size),
        ] {
            e.mem.set_u32(this + offset, value);
        }
        this
    }

    #[test]
    fn hk_data_class_native_get_parent() {
        Diff::new(entry!(
            0x00db_b940,
            hkdataobjectnative_state::hk_data_class_native_get_parent(
                Ptr<HkDataClassNative>,
            ) -> u32
        ))
        .goes_by_address(&[0x00d4_6d50, 0x00d4_6d40])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_class_names(e);
            let world = finding_world(e);
            e.register(CLASS_GET_PARENT, |_, a| {
                answer(if a[0] == 0x6000 { 0x6100 } else { 0 })
            });
            let this = class_native(e, 0x6000 + 4 * case.word(0), world);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_object_native_get_handle() {
        Diff::new(entry!(
            0x00db_ba50,
            hkdataobjectnative_state::hk_data_object_native_get_handle(
                Ptr<HkDataObjectNative>,
                Ptr,
            ) -> Ptr
        ))
        .goes_by_address(&[0x00d4_70f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_has_vtable(e, &[0x6100]);
            let plain = object_native(e, 0x7000, 0x6000, 0);
            let _virtual_object = object_native(e, 0x7001, 0x6100, 0);
            let out = e.mem.alloc(8);
            args![
                if case.word(0) == 0 {
                    plain
                } else {
                    _virtual_object
                },
                out
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_object_native_get_class() {
        Diff::new(entry!(
            0x00db_ba80,
            hkdataobjectnative_state::hk_data_object_native_get_class(
                Ptr<HkDataObjectNative>,
            ) -> u32
        ))
        .goes_by_address(&[0x00d4_6d40])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_class_names(e);
            let world = finding_world(e);
            let this = object_native(e, 0x7000 + 4 * case.word(0), 0x6000, world);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_array_native_get_class() {
        Diff::new(entry!(
            0x00db_bc20,
            hkdataobjectnative_state::hk_data_array_native_get_class(Ptr<HkDataArrayNative>) -> u32
        ))
        .goes_by_address(&[0x00d4_6d40])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_class_names(e);
            let world = finding_world(e);
            let array = array_native(e, world, 0, 0, 0, 0, 0x6000 + 4 * case.word(0), 0);
            args![array].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkdataobjectnative_variant {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::native_data_objects::hkdataobjectnative_variant;
    use engine_typed::havok::native_data_objects::HkDataArrayNative;
    use engine_typed::havok::native_data_objects::HkDataObjectNative;
    #[test]
    fn hk_data_array_native_as_object() {
        Diff::new(entry!(
            0x00db_c000,
            hkdataobjectnative_variant::hk_data_array_native_as_object(
                Ptr<HkDataArrayNative>,
                u32,
            ) -> u32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let pair = e.mem.alloc(8);
            e.mem.set_u32(pair, 0x9100);
            e.mem.set_u32(pair + 4, 0x9200);
            e.register_double(0x00db_b260, |e, a| Ret {
                eax: e.mem.u32(a[1]),
                ..Ret::default()
            });
            let array = e.mem.alloc(0x2c);
            e.mem.set_u32(array + 12, 0x8000);
            e.mem.set_u32(array + 16, pair);
            e.mem.set_u32(array + 20, 1);
            e.mem.set_u32(array + 24, 8);
            e.mem.set_u32(array + 28, 28 - case.word(0));
            args![array, 0u32].to_vec()
        })
        .goes_by_address(&[0x00db_b260])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_object_native_as_array() {
        Diff::new(entry!(
            0x00db_c150,
            hkdataobjectnative_variant::hk_data_object_native_as_array(
                Ptr<HkDataObjectNative>,
                u32,
            )
                -> Ptr<HkDataArrayNative>
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let this = e.mem.alloc(0x18);
            e.mem.set_u32(this + 12, 0x7000);
            e.mem.set_u32(this + 16, 0x6000);
            e.mem.set_u32(this + 20, 0x8000);
            let member = e.mem.alloc(32);
            e.mem.set_u32(member, 0x9100);
            e.register_double(0x00d8_71a0, |e, a| {
                e.mem.set_u32(a[0], a[2]);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(0x00d8_7370, move |_, _| Ret {
                eax: member,
                ..Ret::default()
            });
            e.mem.set_u8(member + 12, 0x1b);
            let header = e.mem.alloc(12);
            e.mem.set_u32(header + 4, 0x3000);
            e.mem.set_u32(header + 8, 3);
            e.register_double(0x00d8_7200, move |_, _| Ret {
                eax: header,
                ..Ret::default()
            });
            let vt = e.mem.alloc(8);
            e.mem.set_u32(vt + 4, 0x0900_0004);
            let allocator = e.mem.alloc(4);
            e.mem.set_u32(allocator, vt);
            let router = e.mem.alloc(0x24);
            e.mem.set_u32(router + 16, allocator);
            e.register_double(0x00c8_5750, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register_double(0x0900_0004, |e, a| Ret {
                eax: e.mem.alloc(a[1]),
                ..Ret::default()
            });
            e.register_double(0x00db_bb90, |e, a| {
                e.mem.set_u32(a[0] + 16, a[2]);
                e.mem.set_u32(a[0] + 20, a[3]);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            args![this, 0x1234u32 + 4 * case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00d8_71a0, 0x00d8_7370, 0x00d8_7200, 0x00c8_5750])
        .goes_by_address(&[0x00db_bb90])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_data_object_native_as_object() {
        Diff::new(entry!(
            0x00db_c4d0,
            hkdataobjectnative_variant::hk_data_object_native_as_object(
                Ptr<HkDataObjectNative>,
                u32,
            ) -> u32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let this = e.mem.alloc(0x18);
            e.mem.set_u32(this + 12, 0x7000);
            e.mem.set_u32(this + 16, 0x6000);
            e.mem.set_u32(this + 20, 0x8000);
            let member = e.mem.alloc(32);
            e.mem.set_u32(member, 0x9100);
            e.register_double(0x00d8_71a0, |e, a| {
                e.mem.set_u32(a[0], a[2]);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            e.register_double(0x00d8_7370, move |_, _| Ret {
                eax: member,
                ..Ret::default()
            });
            let pair = e.mem.alloc(8);
            e.mem.set_u32(pair, 0x9100);
            e.mem.set_u32(pair + 4, 0x9200);
            e.register_double(0x00db_b260, |e, a| Ret {
                eax: e.mem.u32(a[1]),
                ..Ret::default()
            });
            e.mem.set_u8(member + 12, 28);
            e.register_double(0x00d8_7360, move |_, _| Ret {
                eax: pair,
                ..Ret::default()
            });
            args![this, 0x1234u32 + 4 * case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00d8_71a0, 0x00d8_7370, 0x00d8_7360, 0x00db_b260])
        .run()
        .assert_same();
    }
}
