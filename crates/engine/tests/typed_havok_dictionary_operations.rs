//! Differential fixtures for Havok dictionary operations.
use engine as _;
mod hkdataobjectdict_dictionary {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::dictionary_operations::hkdataobjectdict_dictionary;
    #[test]
    fn remove_empty_class_tree() {
        Diff::new(entry!(
            0x00dc_a890,
            hkdataobjectdict_dictionary::remove_empty_class_tree(u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let this = e.mem.alloc(0x100);
            let class = e.mem.alloc(20) + 4 * case.word(0);
            let vt = e.mem.alloc(12);
            e.mem.set_u32(vt + 8, 0x0900_0008);
            e.mem.set_u32(class, vt);
            e.register_double(0x0900_0008, |_, _| Ret {
                eax: 0x9100,
                ..Ret::default()
            });
            e.register_double(0x00d8_7800, |_, _| Ret {
                eax: 0x9200,
                ..Ret::default()
            });
            e.register_double(0x00dc_8e30, |_, _| Ret {
                eax: u32::MAX,
                ..Ret::default()
            });

            args![this, class].to_vec()
        })
        .goes_by_address(&[0x00d8_7800, 0x00dc_8e30])
        .run()
        .assert_same();
    }

    #[test]
    fn reparent_class() {
        Diff::new(entry!(
            0x00dc_aaf0,
            hkdataobjectdict_dictionary::reparent_class(u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let this = e.mem.alloc(0x100);
            let object = e.mem.alloc(0x40);
            let vt = e.mem.alloc(0x20);
            e.mem.set_u32(object, vt);
            let entries = e.mem.alloc(8);
            e.mem.set_u32(entries, object);
            e.mem.set_u32(entries + 4, u32::MAX);
            e.register_double(0x00dc_8e30, |_, _| Ret::default());
            e.register_double(0x00dc_b4b0, |_, _| Ret {
                eax: u32::MAX,
                ..Ret::default()
            });
            e.register_double(0x00dc_9ec0, |e, a| {
                let data = e.mem.u32(a[0]);
                e.mem.set_u32(data, e.mem.u32(a[2]));
                Ret::default()
            });
            e.mem.set_u32(this + 16, entries);
            e.mem.set_u32(vt + 16, 0x0900_0010);
            e.register_double(0x0900_0010, |_, _| Ret {
                eax: 0x9200,
                ..Ret::default()
            });

            args![this, 0x9100u32 + 4 * case.word(0), object].to_vec()
        })
        .goes_by_address(&[0x00dc_8e30, 0x00dc_b4b0, 0x00dc_9ec0])
        .run()
        .assert_same();
    }

    #[test]
    fn object_tracker_retract_casted_object() {
        Diff::new(entry!(
            0x00dc_ab50,
            hkdataobjectdict_dictionary::object_tracker_retract_casted_object(u32, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let this = e.mem.alloc(0x100);
            let object = e.mem.alloc(0x40);
            let vt = e.mem.alloc(0x20);
            e.mem.set_u32(object, vt);
            let entries = e.mem.alloc(8);
            e.mem.set_u32(entries, object);
            e.mem.set_u32(entries + 4, u32::MAX);
            e.register_double(0x00dc_8e30, |_, _| Ret::default());
            e.register_double(0x00dc_b4b0, |_, _| Ret {
                eax: u32::MAX,
                ..Ret::default()
            });
            e.register_double(0x00dc_9ec0, |e, a| {
                let data = e.mem.u32(a[0]);
                e.mem.set_u32(data, e.mem.u32(a[2]));
                Ret::default()
            });
            e.mem.set_u32(this + 48, entries);
            e.mem.set_u32(vt + 8, 0x0900_0008);
            e.register_double(0x0900_0008, |_, _| Ret {
                eax: 0x9100,
                ..Ret::default()
            });

            args![this, object, 0x9200u32 + 4 * case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00dc_8e30, 0x00dc_b4b0, 0x00dc_9ec0])
        .run()
        .assert_same();
    }
}
mod hkdataobjectdict_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::dictionary_operations::hkdataobjectdict_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    pub const ADD_REFERENCE: u32 = 0x00c9_0510;

    pub const ARRAY_GROW: u32 = 0x00c9_0940;

    pub const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    pub const MEM_COPY: u32 = 0x00cb_1260;

    pub const MEM_SET: u32 = 0x00ec_61c0;

    pub const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    pub const STRING_DUP: u32 = 0x00cb_1410;

    pub const STRING_FREE: u32 = 0x00cb_13c0;

    pub const STRING_MAP_CONSTRUCT: u32 = 0x00d8_7790;

    pub const STRING_MAP_DESTRUCT: u32 = 0x00d8_77d0;

    pub const STRING_MAP_FIND_ITERATOR: u32 = 0x00d8_7580;

    pub const STRING_MAP_GET_ITERATOR: u32 = 0x00d8_7410;

    pub const STRING_MAP_GET_NEXT: u32 = 0x00d8_7480;

    pub const STRING_MAP_GET_VALUE: u32 = 0x00d8_7440;

    pub const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;

    pub const STRING_MAP_INSERT: u32 = 0x00d8_74d0;

    pub const STRING_MAP_IS_VALID: u32 = 0x00d8_74b0;

    pub const STRING_MAP_REMOVE: u32 = 0x00d8_7820;

    fn basics(e: &mut Engine) -> (u32, u32, u32) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE);
        e.mem.set_u32(vtable + 8, FREE);
        e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let temp_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(temp_vtable + 0xc, TEMP_ALLOCATE);
        e.mem.set_u32(temp_vtable + 0x10, TEMP_BUFFER_FREE);
        let temp_allocator = e.mem.alloc(8);
        e.mem.set_u32(temp_allocator, temp_vtable);
        let stack = e.mem.alloc(0x2000);
        let block = e.mem.alloc(0x20);
        e.mem.set_u32(block, stack);
        e.mem.set_u32(block + 0xc, temp_allocator);
        e.mem.set_u32(block + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(block));
        e.register(ALLOCATE, |e, a| ret(e.mem.alloc(a[1])));
        e.register(TEMP_ALLOCATE, |e, a| {
            let wanted = e.mem.u32(a[1]);
            ret(e.mem.alloc(wanted))
        });
        for address in [FREE, BUFFER_FREE, TEMP_BUFFER_FREE] {
            e.register(address, |_, _| Ret::default());
        }
        e.register(ARRAY_GROW, |e, a| {
            let capacity = e.mem.u32(a[1] + 8) & 0x3fff_ffff;
            grow(e, a[1], a[2], (capacity * 2).max(4));
            Ret::default()
        });
        e.register(ARRAY_RESERVE, |e, a| {
            grow(e, a[1], a[3], a[2]);
            Ret::default()
        });
        e.register(MEM_COPY, |e, a| {
            for i in 0..a[2] {
                let byte = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, byte);
            }
            ret(a[0])
        });
        e.register(MEM_SET, |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[0] + i, a[1] as u8);
            }
            ret(a[0])
        });
        e.register(STRING_DUP, |e, a| {
            let copy = read_text(e, a[0]);
            ret(text(e, &copy))
        });
        for address in [STRING_FREE, ADD_REFERENCE, REMOVE_REFERENCE] {
            e.register(address, |_, _| Ret::default());
        }
        (block, allocator, stack)
    }

    fn text(e: &mut Engine, text: &str) -> u32 {
        let block = e.mem.alloc(text.len() as u32 + 1);
        for (i, byte) in text.bytes().enumerate() {
            e.mem.set_u8(block + i as u32, byte);
        }
        block
    }

    const ALLOCATE: u32 = 0x0900_e004;

    const BUFFER_FREE: u32 = 0x0900_e010;

    const FREE: u32 = 0x0900_e008;

    const TEMP_ALLOCATE: u32 = 0x0900_e10c;

    const TEMP_BUFFER_FREE: u32 = 0x0900_e110;

    fn grow(e: &mut Engine, array: u32, element_size: u32, capacity: u32) {
        let data = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        let block = e.mem.alloc(capacity * element_size);
        for i in 0..size * element_size {
            let byte = e.mem.u8(data + i);
            e.mem.set_u8(block + i, byte);
        }
        e.mem.set_u32(array, block);
        e.mem.set_u32(array + 8, capacity);
    }

    fn read_text(e: &Engine, address: u32) -> String {
        let mut out = String::new();
        let mut at = address;
        while e.mem.u8(at) != 0 {
            out.push(char::from(e.mem.u8(at)));
            at += 1;
        }
        out
    }

    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    fn struct_fixture(e: &mut Engine) -> (u32, u32, [u32; 2], [u32; 2]) {
        basics(e);
        let maps = string_maps(e);
        let (world, tracker) = make_world(e);
        let (a, b) = (text(e, "a"), text(e, "b"));
        put_entry(&maps, tracker + 0x4c, "a", a, a);
        put_entry(&maps, tracker + 0x4c, "b", b, b);
        let class = class_dict(e, world, &[]);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0x18, class);
        let (first, second) = (stub_object(e, STUB_A, 0x20), stub_object(e, STUB_B, 0x20));
        let records = e.mem.alloc(0x10);
        for (i, (name, array)) in [(a, first), (b, second)].into_iter().enumerate() {
            e.mem.set_u32(records + 8 * i as u32, name);
            e.mem.set_u32(records + 8 * i as u32 + 4, array);
        }
        e.mem.set_u32(this + 0xc, records);
        e.mem.set_u32(this + 0x10, 2);
        e.mem.set_u32(this + 0x14, 2);
        let view = e.mem.alloc(0x14);
        e.mem.set_u32(view + 0xc, this);
        e.mem.set_u32(view + 0x10, 7);
        (this, view, [first, second], [a, b])
    }

    const STUB_A: u32 = 0x0910_0000;

    const STUB_B: u32 = 0x0910_1000;

    fn class_dict(e: &mut Engine, world: u32, members: &[(u32, u32, u32)]) -> u32 {
        let class = e.mem.alloc(0x40);
        e.mem.set_u32(class + 8, 1);
        e.mem.set_u32(class + 0xc, world);

        let data = e.mem.alloc(0x18 + 0x18 * members.len().max(1) as u32) + 0x18;
        for (i, (name, handle, member_type)) in members.iter().enumerate() {
            let record = data + 0x18 * i as u32;
            e.mem.set_u32(record, *name);
            e.mem.set_u32(record + 4, *handle);
            e.mem.set_u32(record + 0x10, *member_type);
        }
        e.mem.set_u32(class + 0x28, data);
        e.mem.set_u32(class + 0x2c, members.len() as u32);
        e.mem.set_u32(class + 0x30, members.len().max(1) as u32);
        class
    }

    fn make_world(e: &mut Engine) -> (u32, u32) {
        let world = e.mem.alloc(0x0c);
        let tracker = e.mem.alloc(0x88);
        e.mem.set_u32(world + 8, tracker);
        (world, tracker)
    }

    fn put_entry(maps: &StringMaps, map: u32, key: &str, pointer: u32, value: u32) {
        maps.borrow_mut()
            .entry(map)
            .or_default()
            .push((key.to_string(), pointer, value));
    }

    fn string_maps(e: &mut Engine) -> StringMaps {
        let state: StringMaps = Rc::default();
        let maps = Rc::clone(&state);
        e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |e, a| {
            let key = read_text(e, a[1]);
            let found = maps
                .borrow()
                .get(&a[0])
                .and_then(|m| m.iter().find(|entry| entry.0 == key).map(|entry| entry.2));
            ret(found.unwrap_or(a[2]))
        });
        let maps = Rc::clone(&state);
        e.register_double(STRING_MAP_INSERT, move |e, a| {
            let key = read_text(e, a[1]);
            let mut maps = maps.borrow_mut();
            let entries = maps.entry(a[0]).or_default();
            match entries.iter_mut().find(|entry| entry.0 == key) {
                Some(entry) => {
                    entry.1 = a[1];
                    entry.2 = a[2];
                }
                None => entries.push((key, a[1], a[2])),
            }
            Ret::default()
        });
        let maps = Rc::clone(&state);
        e.register_double(STRING_MAP_REMOVE, move |e, a| {
            let key = read_text(e, a[1]);
            if let Some(entries) = maps.borrow_mut().get_mut(&a[0]) {
                entries.retain(|entry| entry.0 != key);
            }
            Ret::default()
        });
        let maps = Rc::clone(&state);
        e.register_double(STRING_MAP_FIND_ITERATOR, move |e, a| {
            let key = read_text(e, a[1]);
            let maps = maps.borrow();
            let entries = maps.get(&a[0]);
            let position = entries.and_then(|m| m.iter().position(|entry| entry.0 == key));
            ret(position.unwrap_or(entries.map_or(0, Vec::len)) as u32)
        });
        e.register(STRING_MAP_GET_ITERATOR, |_, _| ret(0));
        let maps = Rc::clone(&state);
        e.register_double(STRING_MAP_IS_VALID, move |e, a| {
            let length = maps.borrow().get(&a[0]).map_or(0, Vec::len);
            e.mem.set_u8(a[1], u8::from((a[2] as usize) < length));
            Ret::default()
        });
        let maps = Rc::clone(&state);
        e.register_double(STRING_MAP_GET_VALUE, move |_, a| {
            ret(maps.borrow()[&a[0]][a[1] as usize].2)
        });
        e.register(STRING_MAP_GET_NEXT, |_, a| ret(a[1] + 1));
        for address in [STRING_MAP_CONSTRUCT, STRING_MAP_DESTRUCT] {
            e.register(address, |_, _| Ret::default());
        }
        state
    }

    fn stub_object(e: &mut Engine, base: u32, size: u32) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for slot in (0..0x80).step_by(4) {
            e.mem.set_u32(vtable + slot, base + slot);
            e.register(base + slot, |_, _| ret(0x99));
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, vtable);
        object
    }

    type StringMaps = Rc<RefCell<std::collections::HashMap<u32, Vec<(String, u32, u32)>>>>;

    #[test]
    fn struct_array_implementation_set_size() {
        Diff::new(entry!(
            0x00dc_b280,
            hkdataobjectdict_sdk::struct_array_implementation_set_size(u32, i32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let (this, _, _arrays, _) = struct_fixture(e);
            args![this, 9i32 - case.word(0) as i32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkdataobjectdict_service {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::dictionary_operations::hkdataobjectdict_service;
    use std::cell::RefCell;
    use std::rc::Rc;
    pub const ADD_REFERENCE: u32 = 0x00c9_0510;

    pub const ARRAY_GROW: u32 = 0x00c9_0940;

    pub const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    pub const DATA_OBJECT_VALUE_AS_INT: u32 = 0x00db_a990;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    pub const MEM_COPY: u32 = 0x00cb_1260;

    pub const MEM_SET: u32 = 0x00ec_61c0;

    pub const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    pub const STRING_DUP: u32 = 0x00cb_1410;

    pub const STRING_FREE: u32 = 0x00cb_13c0;

    pub const STRING_MAP_CONSTRUCT: u32 = 0x00d8_7790;

    pub const STRING_MAP_DESTRUCT: u32 = 0x00d8_77d0;

    pub const STRING_MAP_FIND_ITERATOR: u32 = 0x00d8_7580;

    pub const STRING_MAP_GET_ITERATOR: u32 = 0x00d8_7410;

    pub const STRING_MAP_GET_NEXT: u32 = 0x00d8_7480;

    pub const STRING_MAP_GET_VALUE: u32 = 0x00d8_7440;

    pub const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;

    pub const STRING_MAP_INSERT: u32 = 0x00d8_74d0;

    pub const STRING_MAP_IS_VALID: u32 = 0x00d8_74b0;

    pub const STRING_MAP_REMOVE: u32 = 0x00d8_7820;

    const SLOT_B: u32 = 0x0900_b004;

    const STUB_A: u32 = 0x0910_0000;

    const STUB_B: u32 = 0x0910_1000;

    fn object_with(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for slot in (0..0x80).step_by(4) {
            e.mem.set_u32(vtable + slot, ANY_SLOT);
        }
        e.register(ANY_SLOT, |_, _| Ret::default());
        for &(slot, target) in slots {
            e.mem.set_u32(vtable + slot, target);
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, vtable);
        object
    }

    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    fn struct_fixture(e: &mut Engine) -> (u32, u32, [u32; 2], [u32; 2]) {
        basics(e);
        let maps = string_maps(e);
        let (world, tracker) = make_world(e);
        let (a, b) = (text(e, "a"), text(e, "b"));
        put_entry(&maps, tracker + 0x4c, "a", a, a);
        put_entry(&maps, tracker + 0x4c, "b", b, b);
        let class = class_dict(e, world, &[]);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 0x18, class);
        let (first, second) = (stub_object(e, STUB_A, 0x20), stub_object(e, STUB_B, 0x20));
        let records = e.mem.alloc(0x10);
        for (i, (name, array)) in [(a, first), (b, second)].into_iter().enumerate() {
            e.mem.set_u32(records + 8 * i as u32, name);
            e.mem.set_u32(records + 8 * i as u32 + 4, array);
        }
        e.mem.set_u32(this + 0xc, records);
        e.mem.set_u32(this + 0x10, 2);
        e.mem.set_u32(this + 0x14, 2);
        let view = e.mem.alloc(0x14);
        e.mem.set_u32(view + 0xc, this);
        e.mem.set_u32(view + 0x10, 7);
        (this, view, [first, second], [a, b])
    }

    const ANY_SLOT: u32 = 0x0900_f000;

    fn basics(e: &mut Engine) -> (u32, u32, u32) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE);
        e.mem.set_u32(vtable + 8, FREE);
        e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let temp_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(temp_vtable + 0xc, TEMP_ALLOCATE);
        e.mem.set_u32(temp_vtable + 0x10, TEMP_BUFFER_FREE);
        let temp_allocator = e.mem.alloc(8);
        e.mem.set_u32(temp_allocator, temp_vtable);
        let stack = e.mem.alloc(0x2000);
        let block = e.mem.alloc(0x20);
        e.mem.set_u32(block, stack);
        e.mem.set_u32(block + 0xc, temp_allocator);
        e.mem.set_u32(block + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(block));
        e.register(ALLOCATE, |e, a| ret(e.mem.alloc(a[1])));
        e.register(TEMP_ALLOCATE, |e, a| {
            let wanted = e.mem.u32(a[1]);
            ret(e.mem.alloc(wanted))
        });
        for address in [FREE, BUFFER_FREE, TEMP_BUFFER_FREE] {
            e.register(address, |_, _| Ret::default());
        }
        e.register(ARRAY_GROW, |e, a| {
            let capacity = e.mem.u32(a[1] + 8) & 0x3fff_ffff;
            grow(e, a[1], a[2], (capacity * 2).max(4));
            Ret::default()
        });
        e.register(ARRAY_RESERVE, |e, a| {
            grow(e, a[1], a[3], a[2]);
            Ret::default()
        });
        e.register(MEM_COPY, |e, a| {
            for i in 0..a[2] {
                let byte = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, byte);
            }
            ret(a[0])
        });
        e.register(MEM_SET, |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[0] + i, a[1] as u8);
            }
            ret(a[0])
        });
        e.register(STRING_DUP, |e, a| {
            let copy = read_text(e, a[0]);
            ret(text(e, &copy))
        });
        for address in [STRING_FREE, ADD_REFERENCE, REMOVE_REFERENCE] {
            e.register(address, |_, _| Ret::default());
        }
        (block, allocator, stack)
    }

    fn class_dict(e: &mut Engine, world: u32, members: &[(u32, u32, u32)]) -> u32 {
        let class = e.mem.alloc(0x40);
        e.mem.set_u32(class + 8, 1);
        e.mem.set_u32(class + 0xc, world);

        let data = e.mem.alloc(0x18 + 0x18 * members.len().max(1) as u32) + 0x18;
        for (i, (name, handle, member_type)) in members.iter().enumerate() {
            let record = data + 0x18 * i as u32;
            e.mem.set_u32(record, *name);
            e.mem.set_u32(record + 4, *handle);
            e.mem.set_u32(record + 0x10, *member_type);
        }
        e.mem.set_u32(class + 0x28, data);
        e.mem.set_u32(class + 0x2c, members.len() as u32);
        e.mem.set_u32(class + 0x30, members.len().max(1) as u32);
        class
    }

    fn make_world(e: &mut Engine) -> (u32, u32) {
        let world = e.mem.alloc(0x0c);
        let tracker = e.mem.alloc(0x88);
        e.mem.set_u32(world + 8, tracker);
        (world, tracker)
    }

    fn put_entry(maps: &StringMaps, map: u32, key: &str, pointer: u32, value: u32) {
        maps.borrow_mut()
            .entry(map)
            .or_default()
            .push((key.to_string(), pointer, value));
    }

    fn string_maps(e: &mut Engine) -> StringMaps {
        let state: StringMaps = Rc::default();
        let maps = Rc::clone(&state);
        e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |e, a| {
            let key = read_text(e, a[1]);
            let found = maps
                .borrow()
                .get(&a[0])
                .and_then(|m| m.iter().find(|entry| entry.0 == key).map(|entry| entry.2));
            ret(found.unwrap_or(a[2]))
        });
        let maps = Rc::clone(&state);
        e.register_double(STRING_MAP_INSERT, move |e, a| {
            let key = read_text(e, a[1]);
            let mut maps = maps.borrow_mut();
            let entries = maps.entry(a[0]).or_default();
            match entries.iter_mut().find(|entry| entry.0 == key) {
                Some(entry) => {
                    entry.1 = a[1];
                    entry.2 = a[2];
                }
                None => entries.push((key, a[1], a[2])),
            }
            Ret::default()
        });
        let maps = Rc::clone(&state);
        e.register_double(STRING_MAP_REMOVE, move |e, a| {
            let key = read_text(e, a[1]);
            if let Some(entries) = maps.borrow_mut().get_mut(&a[0]) {
                entries.retain(|entry| entry.0 != key);
            }
            Ret::default()
        });
        let maps = Rc::clone(&state);
        e.register_double(STRING_MAP_FIND_ITERATOR, move |e, a| {
            let key = read_text(e, a[1]);
            let maps = maps.borrow();
            let entries = maps.get(&a[0]);
            let position = entries.and_then(|m| m.iter().position(|entry| entry.0 == key));
            ret(position.unwrap_or(entries.map_or(0, Vec::len)) as u32)
        });
        e.register(STRING_MAP_GET_ITERATOR, |_, _| ret(0));
        let maps = Rc::clone(&state);
        e.register_double(STRING_MAP_IS_VALID, move |e, a| {
            let length = maps.borrow().get(&a[0]).map_or(0, Vec::len);
            e.mem.set_u8(a[1], u8::from((a[2] as usize) < length));
            Ret::default()
        });
        let maps = Rc::clone(&state);
        e.register_double(STRING_MAP_GET_VALUE, move |_, a| {
            ret(maps.borrow()[&a[0]][a[1] as usize].2)
        });
        e.register(STRING_MAP_GET_NEXT, |_, a| ret(a[1] + 1));
        for address in [STRING_MAP_CONSTRUCT, STRING_MAP_DESTRUCT] {
            e.register(address, |_, _| Ret::default());
        }
        state
    }

    fn stub_object(e: &mut Engine, base: u32, size: u32) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for slot in (0..0x80).step_by(4) {
            e.mem.set_u32(vtable + slot, base + slot);
            e.register(base + slot, |_, _| ret(0x99));
        }
        let object = e.mem.alloc(size);
        e.mem.set_u32(object, vtable);
        object
    }

    fn text(e: &mut Engine, text: &str) -> u32 {
        let block = e.mem.alloc(text.len() as u32 + 1);
        for (i, byte) in text.bytes().enumerate() {
            e.mem.set_u8(block + i as u32, byte);
        }
        block
    }

    const ALLOCATE: u32 = 0x0900_e004;

    const BUFFER_FREE: u32 = 0x0900_e010;

    const FREE: u32 = 0x0900_e008;

    type StringMaps = Rc<RefCell<std::collections::HashMap<u32, Vec<(String, u32, u32)>>>>;

    const TEMP_ALLOCATE: u32 = 0x0900_e10c;

    const TEMP_BUFFER_FREE: u32 = 0x0900_e110;

    fn grow(e: &mut Engine, array: u32, element_size: u32, capacity: u32) {
        let data = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        let block = e.mem.alloc(capacity * element_size);
        for i in 0..size * element_size {
            let byte = e.mem.u8(data + i);
            e.mem.set_u8(block + i, byte);
        }
        e.mem.set_u32(array, block);
        e.mem.set_u32(array + 8, capacity);
    }

    fn read_text(e: &Engine, address: u32) -> String {
        let mut out = String::new();
        let mut at = address;
        while e.mem.u8(at) != 0 {
            out.push(char::from(e.mem.u8(at)));
            at += 1;
        }
        out
    }

    #[test]
    fn struct_array_implementation_set_object() {
        Diff::new(entry!(
            0x00dc_b1c0,
            hkdataobjectdict_service::struct_array_implementation_set_object(u32, i32, u32)
        ))
        .goes_by_address(&[0x00dc_af70])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let (this, _, _arrays, _names) = struct_fixture(e);
            for base in [STUB_A, STUB_B] {
                e.register(base + 4, |_, _| ret(1));
            }
            e.register(DATA_OBJECT_VALUE_AS_INT, |_, _| ret(0x55));
            let value = e.mem.alloc(8);
            e.mem.set_u32(value, 0x31);
            e.mem.set_u32(value + 4, 0x32);
            e.register_double(SLOT_B, move |_, _| ret(value));
            let source = object_with(e, 0x20, &[(0xc, SLOT_B)]);
            args![this, 5i32 - case.word(0) as i32, source].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkdataobjectdict_world {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::dictionary_operations::hkdataobjectdict_world;
    pub const ADD_REFERENCE: u32 = 0x00c9_0510;

    pub const ARRAY_GROW: u32 = 0x00c9_0940;

    pub const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    pub const MEM_COPY: u32 = 0x00cb_1260;

    pub const MEM_SET: u32 = 0x00ec_61c0;

    pub const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    pub const STRING_DUP: u32 = 0x00cb_1410;

    pub const STRING_FREE: u32 = 0x00cb_13c0;

    fn basics(e: &mut Engine) -> (u32, u32, u32) {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE);
        e.mem.set_u32(vtable + 8, FREE);
        e.mem.set_u32(vtable + 0x10, BUFFER_FREE);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let temp_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(temp_vtable + 0xc, TEMP_ALLOCATE);
        e.mem.set_u32(temp_vtable + 0x10, TEMP_BUFFER_FREE);
        let temp_allocator = e.mem.alloc(8);
        e.mem.set_u32(temp_allocator, temp_vtable);
        let stack = e.mem.alloc(0x2000);
        let block = e.mem.alloc(0x20);
        e.mem.set_u32(block, stack);
        e.mem.set_u32(block + 0xc, temp_allocator);
        e.mem.set_u32(block + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(block));
        e.register(ALLOCATE, |e, a| ret(e.mem.alloc(a[1])));
        e.register(TEMP_ALLOCATE, |e, a| {
            let wanted = e.mem.u32(a[1]);
            ret(e.mem.alloc(wanted))
        });
        for address in [FREE, BUFFER_FREE, TEMP_BUFFER_FREE] {
            e.register(address, |_, _| Ret::default());
        }
        e.register(ARRAY_GROW, |e, a| {
            let capacity = e.mem.u32(a[1] + 8) & 0x3fff_ffff;
            grow(e, a[1], a[2], (capacity * 2).max(4));
            Ret::default()
        });
        e.register(ARRAY_RESERVE, |e, a| {
            grow(e, a[1], a[3], a[2]);
            Ret::default()
        });
        e.register(MEM_COPY, |e, a| {
            for i in 0..a[2] {
                let byte = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, byte);
            }
            ret(a[0])
        });
        e.register(MEM_SET, |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[0] + i, a[1] as u8);
            }
            ret(a[0])
        });
        e.register(STRING_DUP, |e, a| {
            let copy = read_text(e, a[0]);
            ret(text(e, &copy))
        });
        for address in [STRING_FREE, ADD_REFERENCE, REMOVE_REFERENCE] {
            e.register(address, |_, _| Ret::default());
        }
        (block, allocator, stack)
    }

    fn text(e: &mut Engine, text: &str) -> u32 {
        let block = e.mem.alloc(text.len() as u32 + 1);
        for (i, byte) in text.bytes().enumerate() {
            e.mem.set_u8(block + i as u32, byte);
        }
        block
    }

    const ALLOCATE: u32 = 0x0900_e004;

    const BUFFER_FREE: u32 = 0x0900_e010;

    const FREE: u32 = 0x0900_e008;

    const TEMP_ALLOCATE: u32 = 0x0900_e10c;

    const TEMP_BUFFER_FREE: u32 = 0x0900_e110;

    fn grow(e: &mut Engine, array: u32, element_size: u32, capacity: u32) {
        let data = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        let block = e.mem.alloc(capacity * element_size);
        for i in 0..size * element_size {
            let byte = e.mem.u8(data + i);
            e.mem.set_u8(block + i, byte);
        }
        e.mem.set_u32(array, block);
        e.mem.set_u32(array + 8, capacity);
    }

    fn read_text(e: &Engine, address: u32) -> String {
        let mut out = String::new();
        let mut at = address;
        while e.mem.u8(at) != 0 {
            out.push(char::from(e.mem.u8(at)));
            at += 1;
        }
        out
    }

    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    fn router(e: &mut Engine) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 8, FREE_SLOT);
        e.mem.set_u32(vtable + 0x10, BUF_FREE_SLOT);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let router_block = e.mem.alloc(0x20);
        e.mem.set_u32(router_block + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(router_block));
        e.register(FREE_SLOT, |_, _| Ret::default());
        e.register(BUF_FREE_SLOT, |_, _| Ret::default());
        e.register(ARRAY_RESERVE, |e, a| {
            grow(e, a[1], a[3], a[2]);
            Ret::default()
        });
        e.register(MEM_COPY, |e, a| {
            for i in 0..a[2] {
                let byte = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, byte);
            }
            ret(a[0])
        });
        allocator
    }

    const BUF_FREE_SLOT: u32 = 0x0900_5010;

    const FREE_SLOT: u32 = 0x0900_5008;

    #[test]
    fn int_array_implementation_set_all_ov3() {
        Diff::new(entry!(
            0x00dc_a3c0,
            hkdataobjectdict_world::int_array_implementation_set_all_ov3(u32, u32, i32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            router(e);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this + 0x14, 0x8000_0000);
            let source = e.mem.alloc(8);
            e.mem.write(source, &[0, 5, 0x80]);
            args![this, source, 3i32 - case.word(0) as i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn cstring_array_implementation_destruct() {
        Diff::new(entry!(
            0x00dc_a6b0,
            hkdataobjectdict_world::cstring_array_implementation_destruct(u32)
        ))
        .goes_by_address(&[0x00cb_13c0, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);

            let (_, _allocator, _) = basics(e);
            let this = e.mem.alloc(0x20);
            let data = e.mem.alloc(8);
            e.mem.set_u32(data, 0x1111);
            e.mem.set_u32(data + 4, 0x2222);
            e.mem.set_u32(this + 0xc, data);
            e.mem.set_u32(this + 0x10, 2);
            e.mem.set_u32(this + 0x14, 2 - case.word(0));
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
