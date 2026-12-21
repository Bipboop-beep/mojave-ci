//! Differential fixtures for Havok class metadata.
use engine as _;
mod reflection_havok {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::class_metadata::reflection_havok;
    struct Scene {
        class: u32,
        attributes: u32,
        writer: u32,
        out: u32,
        name: u32,
        index: u32,
        mode: u32,
    }

    fn scene(e: &mut Engine, mode: u32) -> Scene {
        let class = e.mem.alloc(48);
        let parent = e.mem.alloc(48);
        let attributes = e.mem.alloc(8);
        let writer = e.mem.alloc(8);
        let out = e.mem.alloc(8);
        let entries = e.mem.alloc(24);
        let properties = e.mem.alloc(12);
        e.mem.set_u16(properties + 8, 4);
        e.mem.set_u32(attributes, entries);
        e.mem.set_u32(attributes + 4, if mode == 0 { 0 } else { 2 });
        e.mem.set_u32(entries, 1);
        e.mem.set_u32(entries + 12, 2);
        e.mem.set_u32(class + 4, if mode == 0 { 0 } else { parent });
        e.mem
            .set_u32(class + 36, if mode == 0 { 0 } else { attributes });
        for (record, id) in [(parent, 1), (class, 2)] {
            let enums = e.mem.alloc(20);
            let members = e.mem.alloc(24);
            let defaults = e.mem.alloc(32);
            e.mem.set_u32(record, id);
            e.mem.set_u32(record + 12, mode % 2);
            e.mem.set_u32(record + 16, enums);
            e.mem.set_u32(record + 20, u32::from(mode != 0));
            e.mem.set_u32(record + 24, members);
            e.mem.set_u32(record + 28, u32::from(mode != 0));
            e.mem
                .set_u32(record + 32, if mode == 3 { 0 } else { defaults });
            e.mem
                .set_u32(defaults, if mode == 4 { u32::MAX } else { 8 });
            e.mem.set_u32(enums, id);
            e.mem.set_u32(members, id);
            if id == 2 {
                e.mem.set_u32(members + 4, parent);
                e.mem.set_u32(members + 8, enums);
            }
            e.mem
                .set_u32(members + 12, [3, 0x218, 0x907, 0x14, 0x1f][mode as usize]);
            e.mem
                .set_u32(members + 16, if mode == 2 { 0x400 } else { 0x80 });
        }
        e.put_vtable(0x0300_0000, &[0, 0, 0, 0, 0x0300_0100]);
        e.mem.set_u32(writer, 0x0300_0000);
        e.register(0x00cb_0fa0, |_, w| Ret {
            eax: u32::from(w[0] != w[1]),
            ..Ret::default()
        });
        e.register_double(0x00d8_68a0, move |_, _| Ret {
            eax: properties,
            ..Ret::default()
        });
        for a in [
            0x00cb_10d0,
            0x00d6_0830,
            0x00d6_0940,
            0x00d6_0900,
            0x00d6_07b0,
            0x00d6_0590,
            0x00db_7600,
            0x00d8_6980,
            0x00db_7870,
            0x00db_7860,
            0x0300_0100,
        ] {
            e.register(a, |_, _| Ret {
                eax: 4,
                ..Ret::default()
            });
        }
        Scene {
            class,
            attributes,
            writer,
            out,
            mode,
            name: mode,
            index: [0, 0, 1, 1, 1][mode as usize],
        }
    }

    #[test]
    fn hk_custom_attributes_get_attribute() {
        Diff::new(entry!(0x00d4_6cf0, reflection_havok::hk_custom_attributes_get_attribute(Ptr, u32) -> u32))
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let s = scene(e, c.word(0));
            vec![s.attributes, s.name]
        })
        .goes_by_address(&[0x00cb_0fa0])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_class_get_num_interfaces() {
        Diff::new(entry!(0x00d4_6de0, reflection_havok::hk_class_get_num_interfaces(Ptr) -> i32))
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
            .setup(|e, c| {
                let s = scene(e, c.word(0));
                vec![s.class]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn enum_count() {
        Diff::new(entry!(0x00d4_6e30, reflection_havok::enum_count(Ptr) -> i32))
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
            .setup(|e, c| {
                let s = scene(e, c.word(0));
                vec![s.class]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn enum_at() {
        Diff::new(entry!(0x00d4_6e50, reflection_havok::enum_at(Ptr, i32) -> u32))
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
            .setup(|e, c| {
                let s = scene(e, c.word(0));
                vec![s.class, s.index]
            })
            .goes_by_address(&[0x00d4_6e30])
            .run()
            .assert_same();
    }

    #[test]
    fn enum_named() {
        Diff::new(entry!(0x00d4_6e90, reflection_havok::enum_named(Ptr, u32) -> u32))
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
            .setup(|e, c| {
                let s = scene(e, c.word(0));
                vec![s.class, s.name]
            })
            .goes_by_address(&[0x00d4_6e30, 0x00d4_6e50])
            .goes_by_address(&[0x00cb_0fa0])
            .run()
            .assert_same();
    }

    #[test]
    fn hk_class_get_num_members() {
        Diff::new(entry!(0x00d4_6f00, reflection_havok::hk_class_get_num_members(Ptr) -> i32))
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
            .setup(|e, c| {
                let s = scene(e, c.word(0));
                vec![s.class]
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_class_get_member() {
        Diff::new(entry!(0x00d4_6f20, reflection_havok::hk_class_get_member(Ptr, i32) -> u32))
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
            .setup(|e, c| {
                let s = scene(e, c.word(0));
                vec![s.class, s.index]
            })
            .goes_by_address(&[0x00d4_6f00])
            .run()
            .assert_same();
    }

    #[test]
    fn declared_member_named() {
        Diff::new(entry!(0x00d4_6f90, reflection_havok::declared_member_named(Ptr, u32) -> u32))
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
            .setup(|e, c| {
                let s = scene(e, c.word(0));
                vec![s.class, s.name]
            })
            .goes_by_address(&[0x00d4_6f70, 0x00d4_6f80])
            .goes_by_address(&[0x00cb_0fa0])
            .run()
            .assert_same();
    }

    #[test]
    fn hk_class_get_member_by_name() {
        Diff::new(
            entry!(0x00d4_6fe0, reflection_havok::hk_class_get_member_by_name(Ptr, u32) -> u32),
        )
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let s = scene(e, c.word(0));
            vec![s.class, s.name]
        })
        .goes_by_address(&[0x00d4_6f00, 0x00d4_6f20])
        .goes_by_address(&[0x00cb_0fa0])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_class_get_member_index_by_name() {
        Diff::new(entry!(0x00d4_7030, reflection_havok::hk_class_get_member_index_by_name(Ptr, u32) -> i32))
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let s = scene(e, c.word(0));
            vec![s.class, s.name]
        })
        .goes_by_address(&[0x00d4_6f00, 0x00d4_6f20])
        .goes_by_address(&[0x00cb_0fa0])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_class_get_declared_member_index_by_name() {
        Diff::new(entry!(0x00d4_7080, reflection_havok::hk_class_get_declared_member_index_by_name(Ptr, u32) -> i32)).inputs(&[engine_core::typed::diff::Input::Of(&[0,1,2,3,4])]).setup(|e,c|{let s=scene(e,c.word(0));vec![s.class,s.name]}).goes_by_address(&[0x00d4_6f70,0x00d4_6f80]).goes_by_address(&[0x00cb_0fa0])
        .run().assert_same();
    }

    #[test]
    fn hk_class_has_vtable() {
        Diff::new(entry!(0x00d4_70f0, reflection_havok::hk_class_has_vtable(Ptr, Ptr) -> u32))
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
            .setup(|e, c| {
                let s = scene(e, c.word(0));
                vec![s.class, s.out]
            })
            .goes_by_address(&[0x00d4_6d50])
            .run()
            .assert_same();
    }

    #[test]
    fn declared_enum_named() {
        Diff::new(entry!(0x00d4_7300, reflection_havok::declared_enum_named(Ptr, u32) -> u32))
            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
            .setup(|e, c| {
                let s = scene(e, c.word(0));
                vec![s.class, s.name]
            })
            .goes_by_address(&[0x00d4_6ef0, 0x00d4_6ee0])
            .goes_by_address(&[0x00cb_0fa0])
            .run()
            .assert_same();
    }

    #[test]
    fn hk_class_write_signature() {
        Diff::new(entry!(
            0x00d4_7490,
            reflection_havok::hk_class_write_signature(Ptr, u32)
        ))
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            let s = scene(e, c.word(0));
            vec![s.class, s.writer]
        })
        .goes_by_address(&[0x00d8_6920, 0x00d4_7490, 0x00d4_6d50, 0x00d8_6930])
        .goes_by_address(&[
            0x00d6_0830,
            0x00d6_0940,
            0x00d6_0590,
            0x00db_7600,
            0x00d8_68a0,
            0x00cb_10d0,
            0x00d6_07b0,
            0x00d6_0900,
        ])
        .run()
        .assert_same();
    }

    #[test]
    fn initialize_class() {
        Diff::new(entry!(0x00d4_72a0, reflection_havok::initialize_class(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> Ptr)).inputs(&[engine_core::typed::diff::Input::Of(&[0,1,2,3,4])]).setup(|e,c|{let s=scene(e,c.word(0));vec![s.class,1,2,3,4,5,6,7,8,9,10,11,12,s.mode]}).run().assert_same();
    }
}
