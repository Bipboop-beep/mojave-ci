//! Differential fixtures for Havok class and stream ops.
use engine as _;
mod hkbufferedstreamreader_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::class_and_stream_ops::hkbufferedstreamreader_dispatch;
    use engine_typed::havok::HAVOK;
    fn reader(e: &mut Engine, stream: u32, position: u32, end: u32) -> (u32, u32) {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x30, SLOT_REFILL_DOUBLE);
        let this = e.mem.alloc(0x30);
        let buffer = e.mem.alloc(0x800);
        e.mem.write(buffer, b"ABCDEFGH");
        e.mem.set_u32(this, vtable);
        e.mem.set_u32(this + 8, stream);
        e.mem.set_u32(this + 0xc, buffer);
        e.mem.set_u32(this + 0x10, position);
        e.mem.set_u32(this + 0x14, end);
        e.mem.set_u32(this + 0x18, 8);
        e.mem.set_u32(this + 0x1c, 0xffff_ffff);
        e.mem.set_u32(this + 0x20, 0xffff_ffff);
        (this, buffer)
    }

    const SLOT_REFILL_DOUBLE: u32 = 0x0900_0030;

    #[test]
    fn hk_buffered_stream_reader_prepare_buffer_for_refill() {
        Diff::new(entry!(
            0x00d2_b900,
            hkbufferedstreamreader_dispatch::hk_buffered_stream_reader_prepare_buffer_for_refill(
                Ptr
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (this, _) = reader(e, 0, 5 - case.word(0), 9);
            args![this].to_vec()
        })
        .family(&engine_typed::dispatch::DISPATCH)
        .run()
        .assert_same();
    }
}
mod hkclassmember_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::class_and_stream_ops::hkclassmember_dispatch;
    const CLASS_GET_MEMBER: u32 = 0x00d4_6f20;

    const CLASS_GET_NUM_MEMBERS: u32 = 0x00d4_6f00;

    const CLASS_GET_OBJECT_SIZE: u32 = 0x00d4_70d0;

    const TYPE_PROPERTIES: u32 = 0x011b_6ab0;

    fn member(e: &mut Engine, kind: u8, subtype: u8, array_size: i16, flags: u16) -> u32 {
        let m = e.mem.alloc(0x18);
        e.mem.set_u8(m + 0xc, kind);
        e.mem.set_u8(m + 0xd, subtype);
        e.mem.set_i16(m + 0xe, array_size);
        e.mem.set_u16(m + 0x10, flags);
        m
    }

    #[test]
    fn hk_class_member_get_alignment() {
        Diff::new(
            entry!(0x00d8_6a90, hkclassmember_dispatch::hk_class_member_get_alignment(Ptr) -> i32),
        )
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x011b_6000, 0x1000);
            for kind in 0..0x22u32 {
                e.mem
                    .set_i16(TYPE_PROPERTIES + kind * 12 + 8, (kind * 10) as i16);
                e.mem
                    .set_i16(TYPE_PROPERTIES + kind * 12 + 0xa, kind as i16);
            }
            e.register(CLASS_GET_OBJECT_SIZE, |e, a| Ret {
                eax: e.mem.u32(a[0] + 8),
                ..Ret::default()
            });
            e.register(CLASS_GET_NUM_MEMBERS, |e, a| Ret {
                eax: e.mem.u32(a[0] + 0x1c),
                ..Ret::default()
            });
            e.register(CLASS_GET_MEMBER, |e, a| Ret {
                eax: e.mem.u32(a[0] + 0x18) + a[1] * 0x18,
                ..Ret::default()
            });

            let plain = member(e, 4, 0, 0, 0);
            let _eight = member(e, 4, 0, 0, 0x80);
            let _sixteen = member(e, 4, 0, 0, 0x100);
            let _sixteen_both = member(e, 4, 0, 0, 0x180);
            let _big = member(e, 0x20, 0, 0, 0x100);
            let _array = member(e, 0x18, 2, 3, 0x80 + case.word(0) as u16);
            args![plain].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkclassupdate_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::class_and_stream_ops::hkclassupdate_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CLASS_GET_DECLARED_MEMBER: u32 = 0x00d4_6f80;

    const CLASS_GET_MEMBER: u32 = 0x00d4_6f20;

    const CLASS_GET_MEMBER_BY_NAME: u32 = 0x00d4_6fe0;

    const CLASS_GET_NAME: u32 = 0x00d4_6d40;

    const CLASS_GET_NUM_DECLARED_MEMBERS: u32 = 0x00d4_6f70;

    const CLASS_GET_PARENT_OV2: u32 = 0x00d4_6d60;

    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;

    const MAP_INSERT: u32 = 0x00cb_1870;

    const MEMBER_GET_CLASS: u32 = 0x00d8_6920;

    const MEMBER_GET_STRUCT_CLASS: u32 = 0x00d8_6910;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const STR_CMP: u32 = 0x00cb_0fa0;

    const ALLOCATOR: u32 = 0x5a5a_0000;

    const MAP: u32 = 0x0300_0000;

    type MapWords = Rc<RefCell<std::collections::HashMap<(u32, u32), u32>>>;

    fn class(e: &mut Engine, name: &str, parent: u32) -> u32 {
        let c = e.mem.alloc(0x40);
        let n = text(e, name);
        e.mem.set_u32(c, n);
        e.mem.set_u32(c + 4, parent);
        c
    }

    fn members(e: &mut Engine, class: u32, list: &[(&str, u32)]) -> u32 {
        let base = e.mem.alloc(0x18 * list.len().max(1) as u32);
        for (i, (name, member_class)) in list.iter().enumerate() {
            let n = text(e, name);
            e.mem.set_u32(base + 0x18 * i as u32, n);
            e.mem.set_u32(base + 0x18 * i as u32 + 4, *member_class);
        }
        e.mem.set_u32(class + 0x18, base);
        e.mem.set_u32(class + 0x1c, list.len() as u32);
        base
    }

    fn recording_callback(e: &mut Engine, address: u32) -> Rc<RefCell<Vec<(u32, u32)>>> {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a[0]));
            Ret::default()
        });
        seen
    }

    fn text(e: &mut Engine, s: &str) -> u32 {
        let a = e.mem.alloc(s.len() as u32 + 1);
        e.mem.set_cstr(a, s.as_bytes());
        a
    }

    const CLASS_RECORD_CLASS: u32 = 0x0126_ed90;

    const MEMBER_RECORD_CLASS: u32 = 0x0126_ca58;

    const NAME_CONSTRAINT_INSTANCE: u32 = 0x010d_27bc;

    const NAME_HAS_VTABLE: u32 = 0x010e_a4cc;

    const NAME_NUM_IMPLEMENTED_INTERFACES: u32 = 0x010e_5210;

    fn describing_classes(e: &mut Engine) {
        e.map(0x0126_c000, 0x3000);
        e.map(0x010e_5000, 0x1000);
        e.map(0x010e_a000, 0x1000);
        e.map(0x010d_2000, 0x1000);
        e.mem.set_cstr(NAME_HAS_VTABLE, b"hasVtable");
        e.mem
            .set_cstr(NAME_NUM_IMPLEMENTED_INTERFACES, b"numImplementedInterfaces");
        e.mem
            .set_cstr(NAME_CONSTRAINT_INSTANCE, b"hkpConstraintInstance");
        let record = members(
            e,
            CLASS_RECORD_CLASS,
            &[("hasVtable", 0), ("numImplementedInterfaces", 0)],
        );

        e.mem.set_u16(record + 0x12, 0x2c);
        e.mem.set_u16(record + 0x18 + 0x12, 0x0c);
        let described = members(
            e,
            MEMBER_RECORD_CLASS,
            &[("a", 0), ("b", 0), ("c", 0), ("d", 0), ("offset", 0)],
        );
        e.mem.set_u16(described + 4 * 0x18 + 0x12, 0x0d);
    }

    #[test]
    fn walk_members() {
        Diff::new(entry!(
            0x00e0_4af0,
            hkclassupdate_dispatch::walk_members(u32, u32, u32, u32)
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00d4_6f70,
            0x00d4_6f80,
            0x00d8_6920,
            0x00d4_6d60,
        ])
        .goes_by_address(&[0x00cb_1930, 0x00cb_1870])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let words: MapWords = Rc::default();
            let reads = Rc::clone(&words);
            e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| Ret {
                eax: reads.borrow().get(&(a[0], a[1])).copied().unwrap_or(a[2]),
                ..Ret::default()
            });
            let writes = Rc::clone(&words);
            e.register_double(MAP_INSERT, move |_, a| {
                assert_eq!(a[1], ALLOCATOR, "inserted through the router's allocator");
                writes.borrow_mut().insert((a[0], a[2]), a[3]);
                Ret::default()
            });
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, ALLOCATOR);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(STR_CMP, |e, a| {
                let first = e.mem.cstr(a[0]);
                let second = e.mem.cstr(a[1]);
                Ret {
                    eax: first.cmp(&second) as i32 as u32,
                    ..Ret::default()
                }
            });
            e.register(CLASS_GET_NAME, |e, a| Ret {
                eax: e.mem.u32(a[0]),
                ..Ret::default()
            });
            e.register(CLASS_GET_PARENT_OV2, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register(CLASS_GET_NUM_DECLARED_MEMBERS, |e, a| Ret {
                eax: e.mem.u32(a[0] + 0x1c),
                ..Ret::default()
            });
            for address in [CLASS_GET_DECLARED_MEMBER, CLASS_GET_MEMBER] {
                e.register(address, |e, a| Ret {
                    eax: e.mem.u32(a[0] + 0x18) + a[1] * 0x18,
                    ..Ret::default()
                });
            }
            e.register(CLASS_GET_MEMBER_BY_NAME, |e, a| {
                let wanted = e.mem.cstr(a[1]);
                let members = e.mem.u32(a[0] + 0x18);
                let count = e.mem.u32(a[0] + 0x1c);
                let found = (0..count)
                    .map(|i| members + 0x18 * i)
                    .find(|&m| e.mem.cstr(e.mem.u32(m)) == wanted);
                Ret {
                    eax: found.unwrap_or(0),
                    ..Ret::default()
                }
            });
            e.register(MEMBER_GET_CLASS, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register(MEMBER_GET_STRUCT_CLASS, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            let callback = 0x0900_0021;
            let _seen = recording_callback(e, callback);
            let inner = class(e, "Inner", 0);
            let _inner_members = members(e, inner, &[("i0", 0)]);
            let parent = class(e, "Parent", 0);
            let _parent_members = members(e, parent, &[("p0", inner), ("p1", 0)]);
            let c = class(e, "Child", parent);
            let _child_members = members(e, c, &[("c0", 0)]);

            args![c, MAP, 2u32 - case.word(0), callback].to_vec()
        })
        .goes_by_address(&[0x00e0_4af0])
        .run()
        .assert_same();
    }

    #[test]
    fn update_class_version1_inplace() {
        Diff::new(entry!(
            0x00e0_4bb0,
            hkclassupdate_dispatch::update_class_version1_inplace(u32, u32)
        ))
        .goes_by_address(&[
            0x00c8_5750,
            0x00d4_6fe0,
            0x00d4_6d60,
            0x00d4_6f70,
            0x00d4_6f80,
            0x00d8_6910,
        ])
        .goes_by_address(&[0x00cb_1930, 0x00cb_1870])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let words: MapWords = Rc::default();
            let reads = Rc::clone(&words);
            e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| Ret {
                eax: reads.borrow().get(&(a[0], a[1])).copied().unwrap_or(a[2]),
                ..Ret::default()
            });
            let writes = Rc::clone(&words);
            e.register_double(MAP_INSERT, move |_, a| {
                assert_eq!(a[1], ALLOCATOR, "inserted through the router's allocator");
                writes.borrow_mut().insert((a[0], a[2]), a[3]);
                Ret::default()
            });
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, ALLOCATOR);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            e.register(STR_CMP, |e, a| {
                let first = e.mem.cstr(a[0]);
                let second = e.mem.cstr(a[1]);
                Ret {
                    eax: first.cmp(&second) as i32 as u32,
                    ..Ret::default()
                }
            });
            e.register(CLASS_GET_NAME, |e, a| Ret {
                eax: e.mem.u32(a[0]),
                ..Ret::default()
            });
            e.register(CLASS_GET_PARENT_OV2, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register(CLASS_GET_NUM_DECLARED_MEMBERS, |e, a| Ret {
                eax: e.mem.u32(a[0] + 0x1c),
                ..Ret::default()
            });
            for address in [CLASS_GET_DECLARED_MEMBER, CLASS_GET_MEMBER] {
                e.register(address, |e, a| Ret {
                    eax: e.mem.u32(a[0] + 0x18) + a[1] * 0x18,
                    ..Ret::default()
                });
            }
            e.register(CLASS_GET_MEMBER_BY_NAME, |e, a| {
                let wanted = e.mem.cstr(a[1]);
                let members = e.mem.u32(a[0] + 0x18);
                let count = e.mem.u32(a[0] + 0x1c);
                let found = (0..count)
                    .map(|i| members + 0x18 * i)
                    .find(|&m| e.mem.cstr(e.mem.u32(m)) == wanted);
                Ret {
                    eax: found.unwrap_or(0),
                    ..Ret::default()
                }
            });
            e.register(MEMBER_GET_CLASS, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register(MEMBER_GET_STRUCT_CLASS, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            describing_classes(e);
            let root = class(e, "Root", 0);
            let middle = class(e, "Middle", root);
            let c = class(e, "C", middle);
            let nested = class(e, "Nested", 0);
            members(e, c, &[("m", nested)]);
            for class in [root, middle, c, nested] {
                e.mem.set_u32(class + 0x2c, 0x0101_0101);
            }
            e.mem.set_u32(root + 0x2c, 1);
            e.mem.set_u32(root + 0xc, 5 + case.word(0));
            args![c, MAP].to_vec()
        })
        .goes_by_address(&[0x00e0_4bb0])
        .run()
        .assert_same();
    }
}
mod hkclassenum_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::class_and_stream_ops::hkclassenum_group;
    use engine_typed::havok::class_and_stream_ops::HkClassEnum;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    fn make_enum(
        e: &mut Engine,
        name: &[u8],
        items: &[(u32, &[u8])],
    ) -> (Ptr<HkClassEnum>, Vec<u32>) {
        let this: Ptr<HkClassEnum> = e.new_object();
        let enum_name = e.mem.alloc(32);
        e.mem.set_cstr(enum_name, name);
        e.set(this, HkClassEnum::m_name, Ptr::new(enum_name));
        let table = e.mem.alloc(8 * items.len().max(1) as u32);
        let mut names = vec![];
        for (index, (value, text)) in items.iter().enumerate() {
            let string = e.mem.alloc(32);
            e.mem.set_cstr(string, text);
            e.mem.set_u32(table + 8 * index as u32, *value);
            e.mem.set_u32(table + 8 * index as u32 + 4, string);
            names.push(string);
        }
        e.set(this, HkClassEnum::m_items, Ptr::new(table));
        e.set(this, HkClassEnum::m_numItems, items.len() as i32);
        (this, names)
    }

    const STR_CASECMP: u32 = 0x00cb_0fe0;

    const ARCHIVE_CONSTRUCT: u32 = 0x00d6_0830;

    const ARCHIVE_DESTRUCT: u32 = 0x00d6_0590;

    const ARCHIVE_WRITE32: u32 = 0x00d6_0940;

    const ARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;

    const STR_LEN: u32 = 0x00cb_10d0;

    fn double(e: &mut Engine, log: &Log, address: u32, answer: u32) {
        let log = Rc::clone(log);
        e.register_double(address, move |_, a| {
            log.borrow_mut().push((address, a.to_vec()));
            Ret {
                eax: answer,
                ..Ret::default()
            }
        });
    }

    fn install_archive(e: &mut Engine) -> crate::Observations<(String, u32)> {
        let written = Rc::new(RefCell::new(Vec::new()));
        e.register(STR_LEN, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });
        e.register(ARCHIVE_CONSTRUCT, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        let raw = Rc::clone(&written);
        e.register_double(ARCHIVE_WRITE_RAW, move |e, a| {
            let text = String::from_utf8(e.mem.cstr(a[1])[..a[2] as usize].to_vec()).unwrap();
            assert_eq!(text.len() as u32, a[2]);
            raw.borrow_mut().push((format!("raw:{text}"), a[2]));
            Ret::default()
        });
        let words = Rc::clone(&written);
        e.register_double(ARCHIVE_WRITE32, move |_, a| {
            words.borrow_mut().push(("w32".to_string(), a[1]));
            Ret::default()
        });
        e.register(ARCHIVE_DESTRUCT, |_, _| Ret::default());
        written
    }

    type Log = crate::Observations<(u32, Vec<u32>)>;

    const ARRAY_GROW: u32 = 0x00c9_0940;

    fn install_growth(e: &mut Engine, log: &Log) -> u32 {
        let allocator = e.mem.alloc(8);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        double(e, log, MEMORY_ROUTER, router);
        let log = Rc::clone(log);
        e.register_double(ARRAY_GROW, move |e, a| {
            log.borrow_mut().push((ARRAY_GROW, a.to_vec()));
            let buffer = e.mem.alloc(16);
            e.mem.set_u32(a[1], buffer);
            e.mem.set_u32(a[1] + 8, 4);
            Ret::default()
        });
        allocator
    }

    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;

    #[test]
    fn hk_class_enum_get_name_of_value() {
        Diff::new(entry!(
            0x00db_7570,
            hkclassenum_group::hk_class_enum_get_name_of_value(Ptr<HkClassEnum>, u32, u32) -> u32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let (this, _names) = make_enum(e, b"E", &[(1, b"A"), (2, b"B"), (2, b"C")]);
            let out = e.mem.alloc(4);
            args![this, 2u32 - case.word(0), out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_class_enum_get_value_of_name() {
        Diff::new(entry!(
            0x00db_75b0,
            hkclassenum_group::hk_class_enum_get_value_of_name(Ptr<HkClassEnum>, u32, u32) -> u32
        ))
        .goes_by_address(&[0x00cb_0fe0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log = Rc::new(RefCell::new(Vec::new()));
            let (this, names) = make_enum(e, b"E", &[(10, b"A"), (20, b"B"), (30, b"C")]);
            let second = names[1];
            let seen = Rc::clone(&log);
            e.register_double(STR_CASECMP, move |_, a| {
                seen.borrow_mut().push((STR_CASECMP, a.to_vec()));
                Ret {
                    eax: u32::from(a[1] != second),
                    ..Ret::default()
                }
            });
            let out = e.mem.alloc(4);
            let probe = 0x1234_5678 + case.word(0);
            args![this, probe, out].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_class_enum_write_signature() {
        Diff::new(entry!(
            0x00db_7600,
            hkclassenum_group::hk_class_enum_write_signature(Ptr<HkClassEnum>, u32)
        ))
        .goes_by_address(&[0x00d6_0830, 0x00cb_10d0, 0x00d6_07b0, 0x00d6_0590])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log = Rc::new(RefCell::new(Vec::new()));
            let _written = install_archive(e);
            double(e, &log, ARCHIVE_CONSTRUCT, 0);
            let (this, _) = make_enum(e, b"Mode", &[(1, b"On"), (5, b"Off")]);
            let writer = 0x0abc_0000 + 4 * case.word(0);
            args![this, writer].to_vec()
        })
        .goes_by_address(&[0x00d6_0940])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_class_enum_decompose_flags() {
        Diff::new(entry!(
            0x00db_76f0,
            hkclassenum_group::hk_class_enum_decompose_flags(
                Ptr<HkClassEnum>,
                u32,
                u32,
                u32,
            ) -> bool
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let log = Rc::new(RefCell::new(Vec::new()));
            let _allocator = install_growth(e, &log);
            let (this, _names) = make_enum(
                e,
                b"Flags",
                &[(1, b"One"), (2, b"Two"), (4, b"Four"), (6, b"SixOnly")],
            );
            let array = e.mem.alloc(12);
            e.mem.set_u32(array + 4, 9);
            let rest = e.mem.alloc(4);
            args![this, 0x17u32 + case.word(0), array, rest].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkclassmember_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::class_and_stream_ops::hkclassmember_link;
    const CLASS_GET_MEMBER: u32 = 0x00d4_6f20;

    const CLASS_GET_NUM_MEMBERS: u32 = 0x00d4_6f00;

    const CLASS_GET_OBJECT_SIZE: u32 = 0x00d4_70d0;

    const TYPE_PROPERTIES: u32 = 0x011b_6ab0;

    fn member(e: &mut Engine, kind: u8, subtype: u8, array_size: i16, flags: u16) -> u32 {
        let m = e.mem.alloc(0x18);
        e.mem.set_u8(m + 0xc, kind);
        e.mem.set_u8(m + 0xd, subtype);
        e.mem.set_i16(m + 0xe, array_size);
        e.mem.set_u16(m + 0x10, flags);
        m
    }

    #[test]
    fn hk_class_member_get_enum_value() {
        Diff::new(entry!(0x00d8_6b80, hkclassmember_link::hk_class_member_get_enum_value(Ptr, Ptr) -> i32)).goes_by_address(&[0x00d8_6980]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x011b_6000, 0x1000);
        for kind in 0..0x22u32 {
            e.mem
                .set_i16(TYPE_PROPERTIES + kind * 12 + 8, (kind * 10) as i16);
            e.mem
                .set_i16(TYPE_PROPERTIES + kind * 12 + 0xa, kind as i16);
        }
        e.register(CLASS_GET_OBJECT_SIZE, |e, a| Ret {
            eax: e.mem.u32(a[0] + 8),
            ..Ret::default()
        });
        e.register(CLASS_GET_NUM_MEMBERS, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x1c),
            ..Ret::default()
        });
        e.register(CLASS_GET_MEMBER, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x18) + a[1] * 0x18,
            ..Ret::default()
        });

        let data = e.mem.alloc(8);
        e.mem.set_u32(data, 0xffff_fff0);

        e.mem.set_i16(TYPE_PROPERTIES + 12 + 8, 1);
        e.mem.set_i16(TYPE_PROPERTIES + 24 + 8, 2);
        e.mem.set_i16(TYPE_PROPERTIES + 36 + 8, 4);
        e.mem.set_i16(TYPE_PROPERTIES + 48 + 8, 8);
        let byte = member(e, 1, 0, 0, 0);
        let _word = member(e, 2, 0, 0, 0);
        let _dword = member(e, 3, 0, 0, 0);
        let _wide = member(e, 4, 0, 0, 0);
        let _unknown = member(e, 0x13, case.word(0) as u8, 0, 0);
args![byte, data].to_vec()
}).run().assert_same();
    }
}
mod hkbuiltintyperegistry_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::class_and_stream_ops::hkbuiltintyperegistry_sdk;
    const STRING_MAP_INSERT: u32 = 0x00d8_74d0;

    const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;

    const STRING_MAP_GET_ITERATOR: u32 = 0x00d8_7410;

    const STRING_MAP_GET_KEY: u32 = 0x00d8_7430;

    const STRING_MAP_GET_NEXT: u32 = 0x00d8_7480;

    const STRING_MAP_GET_VALUE: u32 = 0x00d8_7440;

    const STRING_MAP_IS_VALID: u32 = 0x00d8_74b0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const RESERVE_MORE: u32 = 0x00c9_0940;

    pub(super) fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }

    const DOUBLE_A: u32 = 0x0900_0a01;

    const DOUBLE_B: u32 = 0x0900_0a02;

    fn object_with(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for (offset, double) in slots {
            e.mem.set_u32(vtable + offset, *double);
            answer(e, *double, 0);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }

    fn entry_with(e: &mut Engine, finish: u32, cleanup: u32) -> u32 {
        let entry = e.mem.alloc(0x10);
        e.mem.set_u32(entry + 4, finish);
        e.mem.set_u32(entry + 8, cleanup);
        entry
    }

    fn iterator_doubles(e: &mut Engine, first: u32, last: u32) {
        answer(e, STRING_MAP_GET_ITERATOR, first);
        e.register_double(STRING_MAP_IS_VALID, move |e, a| {
            e.mem.set_u8(a[1], u8::from(a[2] <= last));
            Ret::default()
        });
        e.register_double(STRING_MAP_GET_NEXT, |_, a| Ret {
            eax: a[1] + 1,
            ..Ret::default()
        });
        e.register_double(STRING_MAP_GET_VALUE, |_, a| Ret {
            eax: a[1] * 100,
            ..Ret::default()
        });
        e.register_double(STRING_MAP_GET_KEY, |_, a| Ret {
            eax: a[1] * 1000,
            ..Ret::default()
        });
    }

    fn router(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let allocator = object_with(e, slots);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        answer(e, MEMORY_ROUTER, router);
        allocator
    }

    fn small_array(e: &mut Engine, capacity: u32) -> u32 {
        let array = e.mem.alloc(16);
        let data = e.mem.alloc(32);
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
        e.register_double(RESERVE_MORE, |e, a| {
            e.mem.set_u32(a[1] + 8, 8);
            Ret::default()
        });
        array
    }

    const NO_KEY: u32 = 0xffff_ffff;

    const DOUBLE_FREE: u32 = 0x0900_0a04;

    #[test]
    fn hk_type_info_registry_finish_loaded_object() {
        Diff::new(entry!(0x00d4_7900, hkbuiltintyperegistry_sdk::hk_type_info_registry_finish_loaded_object(Ptr, u32, u32) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        answer(e, DOUBLE_A, 0);
        let entry = entry_with(e, DOUBLE_A, 0);
        answer(e, STRING_MAP_GET_WITH_DEFAULT, entry);
        let this = e.mem.alloc(0x30);
        e.mem.set_u32(this + 0x18, 5);
args![this, 0x4444u32+case.word(0), 0x8888u32].to_vec()
}).goes_by_address(&[0x00d8_7800])
.run().assert_same();
    }

    #[test]
    fn hk_type_info_registry_cleanup_loaded_object() {
        Diff::new(entry!(0x00d4_7940, hkbuiltintyperegistry_sdk::hk_type_info_registry_cleanup_loaded_object(Ptr, u32, u32) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        answer(e, DOUBLE_A, 0);
        let entry = entry_with(e, 0, DOUBLE_A);
        answer(e, STRING_MAP_GET_WITH_DEFAULT, entry);
        let this = e.mem.alloc(0x30);
args![this, 0x4444u32, 0x8888u32+case.word(0)].to_vec()
}).goes_by_address(&[0x00d8_7800])
.run().assert_same();
    }

    #[test]
    fn hk_type_info_registry_merge() {
        Diff::new(entry!(
            0x00d4_7970,
            hkbuiltintyperegistry_sdk::hk_type_info_registry_merge(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            iterator_doubles(e, 10 - case.word(0), 11 - case.word(0));
            answer(e, STRING_MAP_INSERT, 0);
            let this = e.mem.alloc(0x20);
            let other = e.mem.alloc(0x20);
            args![this, other].to_vec()
        })
        .goes_by_address(&[
            0x00d8_7410,
            0x00d8_74b0,
            0x00d8_7440,
            0x00d8_7430,
            0x00d8_74d0,
            0x00d8_7480,
        ])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_dynamic_class_name_registry_merge() {
        Diff::new(entry!(
            0x00d4_7ad0,
            hkbuiltintyperegistry_sdk::hk_dynamic_class_name_registry_merge(Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            iterator_doubles(e, 10 - case.word(0), 11 - case.word(0));
            let this = object_with(e, &[(0x1c, DOUBLE_A)]);
            let other = e.mem.alloc(0x20);
            args![this, other].to_vec()
        })
        .goes_by_address(&[0x00d8_7410, 0x00d8_74b0, 0x00d8_7440, 0x00d8_7480])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_dynamic_class_name_registry_get_classes() {
        Diff::new(entry!(
            0x00d4_7bb0,
            hkbuiltintyperegistry_sdk::hk_dynamic_class_name_registry_get_classes(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            iterator_doubles(e, 10 - case.word(0), 12 - case.word(0));
            let _allocator = router(e, &[]);
            let this = e.mem.alloc(0x20);
            let array = small_array(e, 2);
            args![this, array].to_vec()
        })
        .goes_by_address(&[0x00d8_7410, 0x00d8_74b0, 0x00d8_7440, 0x00d8_7480])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_vtable_class_registry_get_classes() {
        Diff::new(entry!(
            0x00d4_7ce0,
            hkbuiltintyperegistry_sdk::hk_vtable_class_registry_get_classes(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            router(e, &[]);
            let this = e.mem.alloc(0x20);
            let entries = e.mem.alloc(32);
            for (index, (key, value)) in [(NO_KEY, 0u32), (5, 0x50), (NO_KEY, 0), (7, 0x70)]
                .into_iter()
                .enumerate()
            {
                e.mem.set_u32(entries + 8 * index as u32, key);
                e.mem.set_u32(entries + 8 * index as u32 + 4, value);
            }
            e.mem.set_u32(this + 8, entries);
            e.mem.set_u32(this + 0x10, 3 - case.word(0));
            let array = small_array(e, 8);
            args![this, array].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_dynamic_class_name_registry_merge_ov2() {
        Diff::new(entry!(
            0x00d4_7eb0,
            hkbuiltintyperegistry_sdk::hk_dynamic_class_name_registry_merge_ov2(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let this = object_with(e, &[(0x1c, DOUBLE_A)]);
            let _allocator = router(e, &[(0x10, DOUBLE_FREE)]);

            let block = e.mem.alloc(4 * case.word(0) + 16);
            e.mem.write(block, &[0xa, 0, 0, 0, 0xb, 0, 0, 0]);
            let other = object_with(e, &[(0x14, DOUBLE_B)]);
            e.register_double(DOUBLE_B, move |e, a| {
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 4, 2);
                e.mem.set_u32(a[1] + 8, 4);
                Ret::default()
            });
            args![this, other].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkbufferedstreamreader_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::class_and_stream_ops::hkbufferedstreamreader_service;
    use engine_typed::havok::HAVOK;
    const SLOT_IS_OK: u32 = 0x0900_000c;

    const SLOT_READ: u32 = 0x0900_0010;

    use super::hkbuiltintyperegistry_sdk::answer;

    fn inner_stream(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for slot in [SLOT_IS_OK, SLOT_READ, SLOT_SUPPORTED, SLOT_SEEK, SLOT_TELL] {
            e.mem.set_u32(vtable + (slot & 0xff), slot);
        }
        let stream = e.mem.alloc(0x10);
        e.mem.set_u32(stream, vtable);
        stream
    }

    fn reader(e: &mut Engine, stream: u32, position: u32, end: u32) -> (u32, u32) {
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x30, SLOT_REFILL_DOUBLE);
        let this = e.mem.alloc(0x30);
        let buffer = e.mem.alloc(0x800);
        e.mem.write(buffer, b"ABCDEFGH");
        e.mem.set_u32(this, vtable);
        e.mem.set_u32(this + 8, stream);
        e.mem.set_u32(this + 0xc, buffer);
        e.mem.set_u32(this + 0x10, position);
        e.mem.set_u32(this + 0x14, end);
        e.mem.set_u32(this + 0x18, 8);
        e.mem.set_u32(this + 0x1c, 0xffff_ffff);
        e.mem.set_u32(this + 0x20, 0xffff_ffff);
        (this, buffer)
    }

    fn store_byte(e: &mut Engine, address: u32, value: u8) {
        e.register_double(address, move |e, a| {
            e.mem.set_u8(a[1], value);
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
    }

    const SLOT_REFILL_DOUBLE: u32 = 0x0900_0030;

    const SLOT_SEEK: u32 = 0x0900_0028;

    const SLOT_SUPPORTED: u32 = 0x0900_0024;

    const SLOT_TELL: u32 = 0x0900_002c;

    #[test]
    fn hk_buffered_stream_reader_refill_buffer() {
        Diff::new(entry!(0x00d2_b990, hkbufferedstreamreader_service::hk_buffered_stream_reader_refill_buffer(Ptr) -> bool)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        e.map(0x00fd_f000, 0x1000);


        let stream = inner_stream(e);

        store_byte(e, SLOT_IS_OK, case.word(0) as u8);
        answer(e, SLOT_READ, 0);
        let (this, _) = reader(e, stream, 0, 0);
args![this].to_vec()
}).run().assert_same();
    }
}
mod hkclassmember_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::class_and_stream_ops::hkclassmember_service;
    const CLASS_GET_MEMBER: u32 = 0x00d4_6f20;

    const CLASS_GET_NUM_MEMBERS: u32 = 0x00d4_6f00;

    const CLASS_GET_OBJECT_SIZE: u32 = 0x00d4_70d0;

    const TYPE_PROPERTIES: u32 = 0x011b_6ab0;

    fn member(e: &mut Engine, kind: u8, subtype: u8, array_size: i16, flags: u16) -> u32 {
        let m = e.mem.alloc(0x18);
        e.mem.set_u8(m + 0xc, kind);
        e.mem.set_u8(m + 0xd, subtype);
        e.mem.set_i16(m + 0xe, array_size);
        e.mem.set_u16(m + 0x10, flags);
        m
    }

    #[test]
    fn hk_class_member_get_size_in_bytes() {
        Diff::new(entry!(0x00d8_6980, hkclassmember_service::hk_class_member_get_size_in_bytes(Ptr) -> i32)).goes_by_address(&[0x00d8_6940]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x011b_6000, 0x1000);
        for kind in 0..0x22u32 {
            e.mem
                .set_i16(TYPE_PROPERTIES + kind * 12 + 8, (kind * 10) as i16);
            e.mem
                .set_i16(TYPE_PROPERTIES + kind * 12 + 0xa, kind as i16);
        }
        e.register(CLASS_GET_OBJECT_SIZE, |e, a| Ret {
            eax: e.mem.u32(a[0] + 8),
            ..Ret::default()
        });
        e.register(CLASS_GET_NUM_MEMBERS, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x1c),
            ..Ret::default()
        });
        e.register(CLASS_GET_MEMBER, |e, a| Ret {
            eax: e.mem.u32(a[0] + 0x18) + a[1] * 0x18,
            ..Ret::default()
        });

        let single = member(e, 4, 0, 0, 0);
        let _array = member(e, 4, 0, 5, 0);
        let _negative = member(e, 0x21, case.word(0) as u8, -2, 0);
args![single].to_vec()
}).run().assert_same();
    }
}
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
