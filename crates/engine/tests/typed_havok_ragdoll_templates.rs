//! Differential fixtures for Havok ragdoll templates.
use engine as _;
mod bhkragdolltemplate_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::ragdoll_templates::bhkragdolltemplate_dispatch;
    use engine_typed::havok::HAVOK;
    const CINFO_ARRAY_FREE_SLOT: u32 = 0x010c_8d08;

    const FREE: u32 = 0x7fff_0008;

    fn array_of(e: &mut Engine, vtable: u32, items: &[u32], reserved: u32) -> u32 {
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(array, vtable);
        if reserved != 0 || !items.is_empty() {
            let buffer = e.mem.alloc(4 * reserved.max(items.len() as u32));
            for (index, item) in items.iter().enumerate() {
                e.mem.set_u32(buffer + 4 * index as u32, *item);
            }
            e.mem.set_u32(array + 4, buffer);
        }
        e.mem.set_u32(array + 8, items.len() as u32);
        e.mem.set_u32(array + 0xc, reserved);
        array
    }

    const TYPE_ARRAY_FREE_SLOT: u32 = 0x010c_8d1c;

    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

    const DELETE: u32 = 0x7fff_0004;

    fn counted_object(e: &mut Engine, count: u32) -> u32 {
        let table = vtable_with(e, &[(4, DELETE)]);
        let object = object_with(e, table);
        e.mem.set_u32(object + 4, count);
        object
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

    fn object_with(e: &mut Engine, table: u32) -> u32 {
        let object = e.mem.alloc(0x40);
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

    const FIXED_STRING_ASSIGN: u32 = 0x00a5_b690;

    const FIXED_STRING_DEFAULT: u32 = 0x0109_b220;

    const OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;

    const OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;

    const VTABLE_CINFO_ARRAY: u32 = 0x010c_8d00;

    const VTABLE_TYPE_ARRAY: u32 = 0x010c_8d14;

    #[test]
    fn frees_the_buffer_of_a_cinfo_array() {
        Diff::new(entry!(
            0x00cb_9fd0,
            bhkragdolltemplate_dispatch::frees_the_buffer_of_a_cinfo_array(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(FREE, |_, _| Ret::default());
            e.mem.set_u32(CINFO_ARRAY_FREE_SLOT, FREE);
            let array = array_of(e, 0, &[1, 2, 3 + case.word(0)], 4);
            let _buffer = e.mem.u32(array + 4);
            args![array].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn frees_the_buffer_of_a_type_array() {
        Diff::new(entry!(
            0x00cb_a000,
            bhkragdolltemplate_dispatch::frees_the_buffer_of_a_type_array(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(FREE, |_, _| Ret::default());
            e.mem.set_u32(TYPE_ARRAY_FREE_SLOT, FREE);
            let array = array_of(e, 0, &[1, 2, 3 + case.word(0)], 4);
            let _buffer = e.mem.u32(array + 4);
            args![array].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn releases_the_non_null_pointers() {
        Diff::new(entry!(
            0x00cb_a0d0,
            bhkragdolltemplate_dispatch::releases_the_non_null_pointers(Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            interlocked(e);
            e.register(DELETE, |_, _| Ret::default());
            let shared = counted_object(e, 2);
            let last = counted_object(e, 1);
            let pointers = e.mem.alloc(12);
            e.mem.set_u32(pointers, shared);
            e.mem.set_u32(pointers + 8, last);
            args![0u32, pointers, 3u32 - case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn constructs_a_template_data() {
        Diff::new(entry!(0x00cb_a110, bhkragdolltemplate_dispatch::constructs_a_template_data(Ptr) -> Ptr))
            .goes_by_address(&[0x00a5_d3a0])
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);

                interlocked(e);
                e.register(OBJECT_CONSTRUCT, |_, _| Ret::default());
                e.register(FIXED_STRING_ASSIGN, |_, _| 0x7777u32.into_ret());
                let block = e.mem.alloc(0x10);
                e.mem.set_u32(block, 5+case.word(0));
                let this = e.mem.alloc(0x40);
                for offset in [0x10, 0x14, 0x18, 0x20, 0x24, 0x28] {
                    e.mem.set_u32(this + offset, 0xdead);
                }

                e.set_global(FIXED_STRING_DEFAULT, block + 8);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn destroys_a_template_data() {
        Diff::new(entry!(
            0x00cb_a1d0,
            bhkragdolltemplate_dispatch::destroys_a_template_data(Ptr)
        ))
        .goes_by_address(&[0x00a5_d3d0])
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            interlocked(e);
            e.register(OBJECT_DESTRUCT, |_, _| Ret::default());
            e.register(FREE, |_, _| Ret::default());
            e.register(DELETE, |_, _| Ret::default());
            e.mem.set_u32(CINFO_ARRAY_FREE_SLOT, FREE);
            e.mem.set_u32(TYPE_ARRAY_FREE_SLOT, FREE);
            let table = vtable_with(e, &[(0, DELETE)]);
            let first = object_with(e, table);
            let third = object_with(e, table);
            let this = e.mem.alloc(0x50);
            let cinfos = array_of(e, VTABLE_CINFO_ARRAY, &[first, 0, third], 3);
            let types = array_of(e, VTABLE_TYPE_ARRAY, &[0, 1, 2], 3);
            let _cinfo_buffer = e.mem.u32(cinfos + 4);
            let _type_buffer = e.mem.u32(types + 4);
            for (array, offset) in [(cinfos, 0xc), (types, 0x1c)] {
                for member in [0, 4, 8, 0xc] {
                    let word = e.mem.u32(array + member);
                    e.mem.set_u32(this + offset + member, word);
                }
            }
            let block = e.mem.alloc(0x10);
            e.mem.set_u32(block, 5 + case.word(0));
            e.mem.set_u32(this + 8, block + 8);
            e.set_global(FIXED_STRING_DEFAULT, 0u32);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod bhkragdolltemplate_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::ragdoll_templates::bhkragdolltemplate_link;
    use engine_typed::havok::HAVOK;
    const APPLY_SCALE_BALL_AND_SOCKET: u32 = 0x00cc_96b0;

    const APPLY_SCALE_HINGE: u32 = 0x00cb_d9e0;

    const APPLY_SCALE_MALLEABLE: u32 = 0x00ca_9940;

    const CAPSULE_SHAPE_INIT: u32 = 0x00ca_b0e0;

    const CONSTRAINT_INIT: u32 = 0x00c8_9dd0;

    const HINGE_CONSTRUCT: u32 = 0x009b_a410;

    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

    const LIMITED_HINGE_CONSTRUCT: u32 = 0x00c8_8380;

    const OPERATOR_NEW: u32 = 0x00aa_13e0;

    const REF_OBJECT_CONSTRUCT: u32 = 0x00c8_7c30;

    const VTABLE_BALL_AND_SOCKET: u32 = 0x010c_8b0c;

    const VTABLE_MALLEABLE: u32 = 0x010c_81ac;

    const VTABLE_RAGDOLL_CONSTRAINT: u32 = 0x010c_8bec;

    fn world(e: &mut Engine, types: &[u32]) -> World {
        interlocked(e);
        constructor_doubles(e);
        e.register(OPERATOR_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
        for address in [
            SET_MASS,
            NOTHING,
            TARGET_MASS,
            SET_SHAPE,
            SET_WORLD,
            MAP_DELETE,
            DELETE,
            SET_DATA,
            REMOVE_REFERENCE,
            APPLY_SCALE_BALL_AND_SOCKET,
            APPLY_SCALE_HINGE,
            APPLY_SCALE_MALLEABLE,
        ] {
            e.register(address, |_, _| Ret::default());
        }
        e.register(CAPSULE_SHAPE_INIT, |e, a| {
            e.mem.set_u32(a[0] + 8, SHAPE_ID);
            Ret::default()
        });
        e.register(CREATE_CINFO, |e, _| {
            let block = e.mem.alloc(0x20);
            e.mem.set_u32(block + 0xc, 0xaaa);
            e.mem.set_u32(block + 0x10, 0xbbb);
            (block + 4).into_ret()
        });
        e.register(CLONE, |e, a| {
            for offset in [0x10, 0x14, 0x18] {
                assert_eq!(e.mem.u32(a[1] + offset), 1.0f32.to_bits());
            }
            e.mem.alloc(0x10).into_ret()
        });
        let owner = e.mem.alloc(8);
        let source = e.mem.alloc(0x40);
        e.mem.set_u32(source + 0x1c, owner);
        let cast = e.mem.alloc(0x20);
        let holder_table = vtable_with(e, &[(0x94, GET_WORLD)]);
        let holder = object_with(e, holder_table);
        e.mem.set_u32(cast + 0x10, holder);
        let world_object = e.mem.alloc(0x360);
        e.mem.set_u32(world_object + 0x350, WORLD_WORD);
        e.register_double(GET_WORLD, move |_, _| world_object.into_ret());
        e.register_double(CAST, move |_, _| cast.into_ret());
        let body_table = vtable_with(e, &[(0xc, SET_SHAPE)]);
        let body = e.mem.alloc(0xa0);
        e.mem.set_u32(body, body_table);
        let node = e.mem.alloc(0x10);
        e.mem.set_u32(body + 0x10, node);
        let shape = e.mem.alloc(0x40);
        let shape_owner = e.mem.alloc(0x20);
        e.mem.set_u32(shape_owner + 4, 2);
        e.mem.set_u32(shape_owner + 8, shape);
        e.mem.set_u32(node + 8, shape_owner);
        e.mem.set_u32(holder + 8, body);
        let target_table = vtable_with(e, &[(0xc, TARGET_MASS)]);
        let target = object_with(e, target_table);
        e.register_double(BODY_TARGET, move |_, _| target.into_ret());
        let constraint_table = vtable_with(e, &CONSTRAINT_SLOTS);
        let old_constraint = object_with(e, constraint_table);
        e.mem.set_u32(old_constraint + 4, 1);
        e.mem.set_u32(holder + 0x14, old_constraint);
        for vtable in [
            VTABLE_BALL_AND_SOCKET,
            VTABLE_MALLEABLE,
            VTABLE_RAGDOLL_CONSTRAINT,
        ] {
            for (offset, function) in CONSTRAINT_SLOTS {
                e.mem.set_u32(vtable + offset, function);
            }
        }
        for construct in [HINGE_CONSTRUCT, LIMITED_HINGE_CONSTRUCT] {
            e.register_double(construct, move |e, a| {
                e.mem.set_u32(a[0], constraint_table);
                a[0].into_ret()
            });
        }
        let map_table = vtable_with(e, &[(0, MAP_DELETE)]);
        let map = object_with(e, map_table);
        e.register_double(CLONING_PROCESS_CONSTRUCT, move |e, a| {
            e.mem.set_u32(a[0], map);
            Ret::default()
        });
        let this = e.mem.alloc(0x50);
        let element_buffer = e.mem.alloc(4 * types.len().max(1) as u32);
        let type_buffer = e.mem.alloc(4 * types.len().max(1) as u32);
        let mut elements = vec![];
        for (index, kind) in types.iter().enumerate() {
            let element = e.mem.alloc(0x20);
            let data = e.mem.alloc(0x20);
            e.mem.set_u32(element + 4, data);
            e.mem.set_u32(element_buffer + 4 * index as u32, element);
            e.mem.set_u32(type_buffer + 4 * index as u32, *kind);
            elements.push(element);
        }
        e.mem.set_u32(this + 0x10, element_buffer);
        e.mem.set_u32(this + 0x14, types.len() as u32);
        e.mem.set_u32(this + 0x20, type_buffer);
        e.mem.set_f32(this + 0x2c, 3.5);
        e.mem.set_f32(this + 0x30, 0.25);
        e.mem.set_u32(this + 0x34, 0x7fa0_0001);
        e.mem.set_f32(this + 0x38, 0.25);
        e.mem.set_u32(this + 0x3c, 0x77);
        World { this, source }
    }

    const BODY_TARGET: u32 = 0x00ca_86c0;

    const CAST: u32 = 0x0065_3290;

    const CLONE: u32 = 0x00cf_4a30;

    const CLONING_PROCESS_CONSTRUCT: u32 = 0x004a_d0c0;

    const CONSTRAINT_SLOTS: [(u32, u32); 3] =
        [(4, DELETE), (0x9c, SET_WORLD), (0xb4, CREATE_CINFO)];

    const CREATE_CINFO: u32 = 0x7fff_0210;

    const DELETE: u32 = 0x7fff_0004;

    const GET_WORLD: u32 = 0x7fff_0208;

    const MAP_DELETE: u32 = 0x7fff_0214;

    const NOTHING: u32 = 0x00a2_9680;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const SET_DATA: u32 = 0x00c8_9ac0;

    const SET_MASS: u32 = 0x00ca_88c0;

    const SET_SHAPE: u32 = 0x7fff_0204;

    const SET_WORLD: u32 = 0x7fff_020c;

    const SHAPE_ID: u32 = 0x4444;

    const TARGET_MASS: u32 = 0x7fff_0200;

    const WORLD_WORD: u32 = 0x1234_5678;

    struct World {
        this: u32,
        source: u32,
    }

    fn constructor_doubles(e: &mut Engine) {
        e.register(REF_OBJECT_CONSTRUCT, |_, _| Ret::default());
        e.register(CONSTRAINT_INIT, |_, _| Ret::default());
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

    fn object_with(e: &mut Engine, table: u32) -> u32 {
        let object = e.mem.alloc(0x40);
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

    const ARRAY_REALLOCATE: u32 = 0x00cb_9ce0;

    const EXTRA_DATA_LOAD_BINARY: u32 = 0x00a7_b4a0;

    const STREAM_READ_LINK_ID: u32 = 0x00a6_45b0;

    const VTABLE_TEMPLATE_ARRAY: u32 = 0x010c_8d28;

    fn put_words(e: &mut Engine, s: &Stream, words: &[u32]) {
        for (index, word) in words.iter().enumerate() {
            e.mem.set_u32(s.file + FILE_DATA + 4 * index as u32, *word);
        }
    }

    fn stream(e: &mut Engine) -> Stream {
        let file = e.mem.alloc(0x200);
        e.mem.set_u32(file + 8, FILE_READ);
        e.mem.set_u32(file + 0xc, FILE_WRITE);
        let table = vtable_with(e, &[(0x30, LINK_ID_WRITE)]);
        let stream = e.mem.alloc(0x260);
        e.mem.set_u32(stream, table);
        e.mem.set_u32(stream + 0x24c, file);
        e.mem.set_u32(stream + 0x250, file);
        e.register(FILE_READ, file_read);
        e.register(FILE_WRITE, file_write);
        e.register(LINK_ID_WRITE, |_, _| Ret::default());
        Stream { stream, file }
    }

    fn template_array_doubles(e: &mut Engine) {
        interlocked(e);
        e.register(DELETE, |_, _| Ret::default());
        e.register(FREE, |_, _| Ret::default());
        e.register(ALLOC, |e, a| {
            let buffer = e.mem.alloc(4 * a[1]);
            for index in 0..a[1] {
                e.mem.set_u32(buffer + 4 * index, 0xdead_beef);
            }
            buffer.into_ret()
        });
        e.register(ARRAY_REALLOCATE, |e, a| {
            let old = e.mem.u32(a[0] + 4);
            let buffer = e.mem.alloc(4 * a[1]);
            for index in 0..a[1] {
                let word = if index < a[2] {
                    e.mem.u32(old + 4 * index)
                } else {
                    0xdead_beef
                };
                e.mem.set_u32(buffer + 4 * index, word);
            }
            e.mem.set_u32(a[0] + 4, buffer);
            Ret::default()
        });
        e.mem.set_u32(VTABLE_TEMPLATE_ARRAY + 4, ALLOC);
        e.mem.set_u32(VTABLE_TEMPLATE_ARRAY + 8, FREE);
    }

    const ALLOC: u32 = 0x7fff_000c;

    const FILE_DATA: u32 = 0x40;

    const FILE_READ: u32 = 0x7fff_0100;

    const FILE_WRITE: u32 = 0x7fff_0104;

    const FREE: u32 = 0x7fff_0008;

    const LINK_ID_WRITE: u32 = 0x7fff_0030;

    struct Stream {
        stream: u32,
        file: u32,
    }

    fn file_read(e: &mut Engine, a: &[u32]) -> Ret {
        let position = e.mem.u32(a[0] + 4);
        let data = e.mem.bytes(a[0] + FILE_DATA + position, a[2]);
        e.mem.write(a[1], &data);
        a[2].into_ret()
    }

    fn file_write(e: &mut Engine, a: &[u32]) -> Ret {
        let position = e.mem.u32(a[0] + 4);
        let data = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0] + FILE_DATA + position, &data);
        a[2].into_ret()
    }

    #[test]
    fn rebuilds_the_body_and_the_constraints_from_the_template() {
        Diff::new(entry!(
            0x00cb_a6f0,
            bhkragdolltemplate_link::rebuilds_the_body_and_the_constraints_from_the_template(
                Ptr, Ptr, f32
            )
        ))
        .goes_by_address(&[0x00ca_86c0, 0x00cb_9a90])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .goes_by_address(&[
            0x0065_3290,
            0x00a2_9680,
            0x00aa_13e0,
            0x004a_d0c0,
            0x00cb_9b30,
            0x00cf_4a30,
            0x00c8_9ac0,
            0x009b_a410,
            0x00c8_8380,
            0x00cb_9b80,
            0x00cb_9a10,
        ])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let w = world(e, &[0, 1, 2, 7, 13]);
            args![w.this, w.source, 2.0f32 + case.word(0) as f32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_ragdoll_template_load_binary() {
        Diff::new(entry!(
            0x00cb_b050,
            bhkragdolltemplate_link::bhk_ragdoll_template_load_binary(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00a7_b4a0])
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            template_array_doubles(e);
            e.register(EXTRA_DATA_LOAD_BINARY, |_, _| Ret::default());
            e.register(STREAM_READ_LINK_ID, |_, _| Ret::default());
            let s = stream(e);
            put_words(e, &s, &[2 - case.word(0)]);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0xc, VTABLE_TEMPLATE_ARRAY);
            args![this, s.stream].to_vec()
        })
        .goes_by_address(&[0x00a6_45b0])
        .run()
        .assert_same();
    }
}
mod bhkragdolltemplate_object {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::ragdoll_templates::bhkragdolltemplate_object;
    use engine_typed::havok::HAVOK;
    const MEMMOVE: u32 = 0x00ec_7230;

    const EXTRA_DATA_REGISTER_STREAMABLES: u32 = 0x00a7_b290;

    const ITEM_REGISTER: u32 = 0x7fff_0054;

    fn object_with(e: &mut Engine, table: u32) -> u32 {
        let object = e.mem.alloc(0x40);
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

    const OBJECT_SAVE_BINARY: u32 = 0x00a8_9af0;

    const STREAM_SAVE_FIXED_STRING: u32 = 0x00a6_41f0;

    const CINFO_SAVE: u32 = 0x7fff_0010;

    fn stream(e: &mut Engine) -> Stream {
        let file = e.mem.alloc(0x200);
        e.mem.set_u32(file + 8, FILE_READ);
        e.mem.set_u32(file + 0xc, FILE_WRITE);
        let table = vtable_with(e, &[(0x30, LINK_ID_WRITE)]);
        let stream = e.mem.alloc(0x260);
        e.mem.set_u32(stream, table);
        e.mem.set_u32(stream + 0x24c, file);
        e.mem.set_u32(stream + 0x250, file);
        e.register(FILE_READ, file_read);
        e.register(FILE_WRITE, file_write);
        e.register(LINK_ID_WRITE, |_, _| Ret::default());
        Stream { stream, file }
    }

    const FILE_READ: u32 = 0x7fff_0100;

    const FILE_WRITE: u32 = 0x7fff_0104;

    const LINK_ID_WRITE: u32 = 0x7fff_0030;

    struct Stream {
        stream: u32,
        file: u32,
    }

    fn file_read(e: &mut Engine, a: &[u32]) -> Ret {
        let position = e.mem.u32(a[0] + 4);
        let data = e.mem.bytes(a[0] + FILE_DATA + position, a[2]);
        e.mem.write(a[1], &data);
        a[2].into_ret()
    }

    fn file_write(e: &mut Engine, a: &[u32]) -> Ret {
        let position = e.mem.u32(a[0] + 4);
        let data = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0] + FILE_DATA + position, &data);
        a[2].into_ret()
    }

    const FILE_DATA: u32 = 0x40;

    const EXTRA_DATA_LINK_OBJECT: u32 = 0x00a7_b3b0;

    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

    const STREAM_GET_LINK_OBJECT: u32 = 0x00a6_3430;

    const DELETE: u32 = 0x7fff_0004;

    fn counted_object(e: &mut Engine, count: u32) -> u32 {
        let table = vtable_with(e, &[(4, DELETE)]);
        let object = object_with(e, table);
        e.mem.set_u32(object + 4, count);
        object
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

    const EXTRA_DATA_SAVE_BINARY: u32 = 0x00a7_b2c0;

    const ARRAY_REALLOCATE: u32 = 0x00cb_9ce0;

    const OBJECT_LOAD_BINARY: u32 = 0x00a5_d610;

    const STREAM_LOAD_FIXED_STRING: u32 = 0x00a6_4df0;

    const VTABLE_BALL_AND_SOCKET_CINFO: u32 = 0x010c_8cc8;

    const VTABLE_CINFO_ARRAY: u32 = 0x010c_8d00;

    const VTABLE_HINGE_CINFO: u32 = 0x0108_ff98;

    const VTABLE_LIMITED_HINGE_CINFO: u32 = 0x010c_5dc0;

    const VTABLE_MALLEABLE_CINFO: u32 = 0x010c_8288;

    const VTABLE_RAGDOLL_CINFO: u32 = 0x010c_8ce4;

    const VTABLE_TYPE_ARRAY: u32 = 0x010c_8d14;

    fn empty_template_data(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0x50);
        e.mem.set_u32(this + 0xc, VTABLE_CINFO_ARRAY);
        e.mem.set_u32(this + 0x1c, VTABLE_TYPE_ARRAY);
        this
    }

    fn load_doubles(e: &mut Engine) {
        e.register(OBJECT_LOAD_BINARY, |_, _| Ret::default());
        e.register(STREAM_LOAD_FIXED_STRING, |_, _| Ret::default());
        e.register(CINFO_LOAD, |_, _| Ret::default());
        e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
        e.register(ARRAY_REALLOCATE, |e, a| {
            let buffer = e.mem.alloc(4 * a[1]);
            e.mem.set_u32(a[0] + 4, buffer);
            Ret::default()
        });
        e.register(ALLOC, |e, a| e.mem.alloc(4 * a[1]).into_ret());
        e.register(FREE, |_, _| Ret::default());
        for vtable in [
            VTABLE_BALL_AND_SOCKET_CINFO,
            VTABLE_HINGE_CINFO,
            VTABLE_LIMITED_HINGE_CINFO,
            VTABLE_RAGDOLL_CINFO,
            VTABLE_MALLEABLE_CINFO,
        ] {
            e.mem.set_u32(vtable + 8, CINFO_LOAD);
        }
        for vtable in [VTABLE_CINFO_ARRAY, VTABLE_TYPE_ARRAY] {
            e.mem.set_u32(vtable + 4, ALLOC);
            e.mem.set_u32(vtable + 8, FREE);
        }
    }

    fn put_words(e: &mut Engine, s: &Stream, words: &[u32]) {
        for (index, word) in words.iter().enumerate() {
            e.mem.set_u32(s.file + FILE_DATA + 4 * index as u32, *word);
        }
    }

    const ALLOC: u32 = 0x7fff_000c;

    const CINFO_LOAD: u32 = 0x7fff_0014;

    const FREE: u32 = 0x7fff_0008;

    const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

    #[test]
    fn moves_items_forwards_or_backwards_one_by_one() {
        Diff::new(entry!(
            0x00cb_9930,
            bhkragdolltemplate_object::moves_items_forwards_or_backwards_one_by_one(
                Ptr, u32, u32, u32
            )
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .goes_by_address(&[0x00ec_7230])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(MEMMOVE, |_, _| Ret::default());
            args![0u32, 0x1000u32, 0x2000u32 + case.word(0), 3u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_ragdoll_template_register_streamables() {
        Diff::new(entry!(0x00cb_9c70, bhkragdolltemplate_object::bhk_ragdoll_template_register_streamables(Ptr, Ptr) -> u8))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0100_0000, 0x0030_0000);

                e.register(EXTRA_DATA_REGISTER_STREAMABLES, |_, a| a[1].into_ret());
                e.register(ITEM_REGISTER, |_, _| Ret::default());
                let table = vtable_with(e, &[(0x54, ITEM_REGISTER)]);
                let first = object_with(e, table);
                let second = object_with(e, table);
                let buffer = e.mem.alloc(8);
                e.mem.set_u32(buffer, first);
                e.mem.set_u32(buffer + 4, second);
                let this = e.mem.alloc(0x20);
                e.mem.set_u32(this + 0x10, buffer);
                e.mem.set_u32(this + 0x14, 2-case.word(0));
                args![this, 1u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn bhk_ragdoll_template_data_save_binary() {
        Diff::new(entry!(
            0x00cb_9d80,
            bhkragdolltemplate_object::bhk_ragdoll_template_data_save_binary(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .goes_by_address(&[0x00a8_9af0])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(OBJECT_SAVE_BINARY, |_, _| Ret::default());
            e.register(STREAM_SAVE_FIXED_STRING, |_, _| Ret::default());
            e.register(CINFO_SAVE, |_, _| Ret::default());
            let s = stream(e);
            let table = vtable_with(e, &[(0xc, CINFO_SAVE)]);
            let first = object_with(e, table);
            let second = object_with(e, table);
            let cinfos = e.mem.alloc(8);
            e.mem.set_u32(cinfos, first);
            e.mem.set_u32(cinfos + 4, second);
            let types = e.mem.alloc(8);
            e.mem.set_u32(types, 7);
            e.mem.set_u32(types + 4, 13);
            let this = e.mem.alloc(0x50);
            e.mem.set_u32(this + 0x10, cinfos);
            e.mem.set_u32(this + 0x14, 2);
            e.mem.set_u32(this + 0x20, types);
            for (index, word) in [10u32, 11 + case.word(0), 12, 13, 14]
                .into_iter()
                .enumerate()
            {
                e.mem.set_u32(this + 0x2c + 4 * index as u32, word);
            }
            args![this, s.stream].to_vec()
        })
        .goes_by_address(&[0x00a6_41f0])
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_ragdoll_template_link_object() {
        Diff::new(entry!(
            0x00cb_9ee0,
            bhkragdolltemplate_object::bhk_ragdoll_template_link_object(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00a7_b3b0])
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            interlocked(e);
            e.register(EXTRA_DATA_LINK_OBJECT, |_, _| Ret::default());
            e.register(DELETE, |_, _| Ret::default());
            let replaced = counted_object(e, 1);
            let kept = counted_object(e, 1);
            let fresh = counted_object(e, 0);
            let buffer = e.mem.alloc(8);
            e.mem.set_u32(buffer, replaced);
            e.mem.set_u32(buffer + 4, kept);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x10, buffer);
            e.mem.set_u32(this + 0x14, 2);
            let mut answers = vec![fresh, kept].into_iter();
            e.register_double(STREAM_GET_LINK_OBJECT, move |_, _| {
                answers.next().unwrap().into_ret()
            });
            args![this, 0x9000u32 + case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00a6_3430])
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_ragdoll_template_save_binary() {
        Diff::new(entry!(
            0x00cb_9f60,
            bhkragdolltemplate_object::bhk_ragdoll_template_save_binary(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00a7_b2c0])
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            e.register(EXTRA_DATA_SAVE_BINARY, |_, _| Ret::default());
            let s = stream(e);
            let buffer = e.mem.alloc(8);
            e.mem.set_u32(buffer, 0x1111);
            e.mem.set_u32(buffer + 4, 0x2222 + case.word(0));
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x10, buffer);
            e.mem.set_u32(this + 0x14, 2);
            args![this, s.stream].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_ragdoll_template_data_load_binary() {
        Diff::new(entry!(
            0x00cb_a340,
            bhkragdolltemplate_object::bhk_ragdoll_template_data_load_binary(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00a5_d610])
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            load_doubles(e);
            let this = empty_template_data(e);
            let s = stream(e);
            put_words(e, &s, &[1 + case.word(0), 2, 3, 4, 5, 5, 0, 1, 2, 7, 13]);
            args![this, s.stream].to_vec()
        })
        .goes_by_address(&[0x00a6_4df0])
        .run()
        .assert_same();
    }
}
mod bhkragdolltemplate_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::ragdoll_templates::bhkragdolltemplate_service;
    use engine_typed::havok::HAVOK;
    const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

    fn array_of(e: &mut Engine, vtable: u32, items: &[u32], reserved: u32) -> u32 {
        let array = e.mem.alloc(0x10);
        e.mem.set_u32(array, vtable);
        if reserved != 0 || !items.is_empty() {
            let buffer = e.mem.alloc(4 * reserved.max(items.len() as u32));
            for (index, item) in items.iter().enumerate() {
                e.mem.set_u32(buffer + 4 * index as u32, *item);
            }
            e.mem.set_u32(array + 4, buffer);
        }
        e.mem.set_u32(array + 8, items.len() as u32);
        e.mem.set_u32(array + 0xc, reserved);
        array
    }

    const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

    const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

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

    const ARRAY_REALLOCATE: u32 = 0x00cb_9ce0;

    const VTABLE_TEMPLATE_ARRAY: u32 = 0x010c_8d28;

    fn counted_object(e: &mut Engine, count: u32) -> u32 {
        let table = vtable_with(e, &[(4, DELETE)]);
        let object = object_with(e, table);
        e.mem.set_u32(object + 4, count);
        object
    }

    fn template_array(e: &mut Engine, items: &[u32], reserved: u32) -> u32 {
        array_of(e, VTABLE_TEMPLATE_ARRAY, items, reserved)
    }

    fn template_array_doubles(e: &mut Engine) {
        interlocked(e);
        e.register(DELETE, |_, _| Ret::default());
        e.register(FREE, |_, _| Ret::default());
        e.register(ALLOC, |e, a| {
            let buffer = e.mem.alloc(4 * a[1]);
            for index in 0..a[1] {
                e.mem.set_u32(buffer + 4 * index, 0xdead_beef);
            }
            buffer.into_ret()
        });
        e.register(ARRAY_REALLOCATE, |e, a| {
            let old = e.mem.u32(a[0] + 4);
            let buffer = e.mem.alloc(4 * a[1]);
            for index in 0..a[1] {
                let word = if index < a[2] {
                    e.mem.u32(old + 4 * index)
                } else {
                    0xdead_beef
                };
                e.mem.set_u32(buffer + 4 * index, word);
            }
            e.mem.set_u32(a[0] + 4, buffer);
            Ret::default()
        });
        e.mem.set_u32(VTABLE_TEMPLATE_ARRAY + 4, ALLOC);
        e.mem.set_u32(VTABLE_TEMPLATE_ARRAY + 8, FREE);
    }

    const ALLOC: u32 = 0x7fff_000c;

    const DELETE: u32 = 0x7fff_0004;

    const FREE: u32 = 0x7fff_0008;

    fn object_with(e: &mut Engine, table: u32) -> u32 {
        let object = e.mem.alloc(0x40);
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

    const EXTRA_DATA_DESTRUCT: u32 = 0x00a7_b300;

    #[test]
    fn releases_the_items_and_frees_the_buffer() {
        Diff::new(entry!(
            0x00cb_adb0,
            bhkragdolltemplate_service::releases_the_items_and_frees_the_buffer(Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            template_array_doubles(e);
            let first = counted_object(e, 1);
            let second = counted_object(e, 2 + case.word(0));
            let array = template_array(e, &[first, second], 2);
            let _buffer = e.mem.u32(array + 4);
            args![array].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn bhk_template_array_scalar_deleting_destructor() {
        Diff::new(entry!(0x00cb_aec0, bhkragdolltemplate_service::bhk_template_array_scalar_deleting_destructor(Ptr, u32) -> Ptr)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);


        template_array_doubles(e);
        e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
        let first = counted_object(e, 1);
        let second = counted_object(e, 2);
        let array = template_array(e, &[first, second], 2);
        let _buffer = e.mem.u32(array + 4);
args![array, 0xfffe_u32+case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn destroys_a_template() {
        Diff::new(entry!(
            0x00cb_af90,
            bhkragdolltemplate_service::destroys_a_template(Ptr)
        ))
        .goes_by_address(&[0x00a7_b300])
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            template_array_doubles(e);
            e.register(EXTRA_DATA_DESTRUCT, |_, _| Ret::default());
            let first = counted_object(e, 1 + case.word(0));
            let this = e.mem.alloc(0x20);
            let items = template_array(e, &[first], 1);
            let _buffer = e.mem.u32(items + 4);
            for (member, offset) in [(0, 0xc), (4, 0x10), (8, 0x14), (0xc, 0x18)] {
                let word = e.mem.u32(items + member);
                e.mem.set_u32(this + offset, word);
            }
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
