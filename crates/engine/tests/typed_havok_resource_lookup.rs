//! Differential checks for memory resource lookup and container initialization.
use engine as _;
mod resources {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::resource_lookup::resources;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const LOGGER_GLOBAL: u32 = 0x0126_8360;

    const MEMBER_CLASS: u32 = 0x00d8_6920;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const STREAM_APPEND: u32 = 0x00cc_01c0;

    const STREAM_APPEND_STRING_PTR: u32 = 0x00cc_05a0;

    const STREAM_CONSTRUCTOR: u32 = 0x00cb_1600;

    const STREAM_DESTRUCTOR: u32 = 0x00cc_00e0;

    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;

    const STRING_PTR_CONSTRUCT: u32 = 0x00cb_0a60;

    const STRING_PTR_CONSTRUCT_COPY: u32 = 0x00cb_0b80;

    const STRING_PTR_CONSTRUCT_FROM_TEXT: u32 = 0x00cb_0a70;

    const STRING_PTR_DESTRUCT: u32 = 0x00cb_0c00;

    const ALLOCATE_SLOT: u32 = 0x0900_0001;

    const FREE_ARRAY_SLOT: u32 = 0x0900_0003;

    const FREE_BLOCK_SLOT: u32 = 0x0900_0002;

    const LOGGER_SLOT: u32 = 0x0900_0005;

    type Log = Rc<RefCell<Vec<String>>>;

    const TEMP_FREE_ARRAY_SLOT: u32 = 0x0900_0004;

    struct World<'a> {
        e: &'a mut Engine,
    }

    fn pointers(e: &mut Engine, items: &[u32], capacity: u32) -> u32 {
        let data = e.mem.alloc(4 * capacity.max(1));
        for (i, item) in items.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *item);
        }
        let record = e.mem.alloc(0xc);
        e.mem.set_u32(record, data);
        e.mem.set_u32(record + 4, items.len() as u32);
        e.mem.set_u32(record + 8, capacity);
        record
    }

    fn text(e: &mut Engine, bytes: &[u8]) -> u32 {
        let block = e.mem.alloc(bytes.len() as u32 + 1);
        e.mem.set_cstr(block, bytes);
        block
    }

    const ACCESSOR_AS_POINTER: u32 = 0x00d8_7210;

    const ACCESSOR_CLASS_MEMBER: u32 = 0x00d8_7370;

    const CLASS_CHAIN_CONTAINS: u32 = 0x00d4_6d80;

    const CLASS_NAME: u32 = 0x00d4_6d40;

    fn install_class_doubles(e: &mut Engine) {
        e.register(ACCESSOR_CLASS_MEMBER, |e, a| Ret {
            eax: e.mem.u32(a[0] + 4),
            ..Ret::default()
        });
        e.register(MEMBER_CLASS, |e, a| Ret {
            eax: e.mem.u32(a[0] + 4),
            ..Ret::default()
        });
        e.register(CLASS_NAME, |e, a| Ret {
            eax: e.mem.u32(a[0]),
            ..Ret::default()
        });
        e.register(CLASS_CHAIN_CONTAINS, |e, a| {
            let found = a[2] == a[0] || e.mem.u32(a[2] + 4) == a[0];
            e.mem.set_u8(a[1], u8::from(found));
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        e.register(ACCESSOR_AS_POINTER, |e, a| Ret {
            eax: e.mem.u32(a[0]) + 4 * a[1],
            ..Ret::default()
        });
    }

    fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for (slot, target) in slots {
            e.mem.set_u32(vtable + slot, *target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }

    const STRING_COMPARE: u32 = 0x00cb_0fa0;

    const GET_CLASS_SLOT: u32 = 0x0900_0049;

    const GET_NAME_SLOT: u32 = 0x0900_0048;

    #[test]
    fn find_resource_by_name() {
        Diff::new(entry!(
            0x00e2_edb0,
            resources::find_resource_by_name(Ptr, u32, u32, u32) -> u32
        ))
        .goes_by_address(&[0x00c8_5750, 0x00cb_0fa0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0126_8000, 0x1000);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let seen = Rc::clone(&log);
            e.register_double(ALLOCATE_SLOT, move |e, a| {
                seen.borrow_mut().push(format!("allocate:{:x}", a[1]));
                Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(FREE_BLOCK_SLOT, move |_, a| {
                seen.borrow_mut().push(format!("free-block:{:x}", a[2]));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(FREE_ARRAY_SLOT, move |_, a| {
                seen.borrow_mut().push(format!("free-array:{:x}", a[2]));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(TEMP_FREE_ARRAY_SLOT, move |_, a| {
                seen.borrow_mut().push(format!("temp-free:{:x}", a[2]));
                Ret::default()
            });
            let heap_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(heap_vtable + 4, ALLOCATE_SLOT);
            e.mem.set_u32(heap_vtable + 8, FREE_BLOCK_SLOT);
            e.mem.set_u32(heap_vtable + 0x10, FREE_ARRAY_SLOT);
            let heap = e.mem.alloc(0x10);
            e.mem.set_u32(heap, heap_vtable);
            let temp_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(temp_vtable + 0x10, TEMP_FREE_ARRAY_SLOT);
            let temp = e.mem.alloc(0x10);
            e.mem.set_u32(temp, temp_vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, heap);
            e.mem.set_u32(router + 0xc, temp);
            e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                eax: router,
                ..Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(ADD_REFERENCE, move |_, a| {
                seen.borrow_mut().push(format!("add:{:x}", a[0]));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(REMOVE_REFERENCE, move |_, a| {
                seen.borrow_mut().push(format!("remove:{:x}", a[0]));
                Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                seen.borrow_mut().push(format!("more:{:x}", a[2]));
                let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff).max(2) * 2;
                let size = e.mem.u32(a[1] + 4);
                let block = e.mem.alloc(capacity * a[2]);
                let old = e.mem.u32(a[1]);
                if old != 0 {
                    let bytes = e.mem.bytes(old, size * a[2]);
                    e.mem.write(block, &bytes);
                }
                e.mem.set_u32(a[1], block);
                e.mem.set_u32(a[1] + 8, capacity);
                Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(STRING_PTR_CONSTRUCT, move |e, a| {
                seen.borrow_mut().push(format!("string-new:{:x}", a[0]));
                e.mem.set_u32(a[0], 0);
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(STRING_PTR_ASSIGN, move |e, a| {
                seen.borrow_mut()
                    .push(format!("string-assign:{:x}:{:x}", a[0], a[1]));
                e.mem.set_u32(a[0], a[1]);
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(STRING_PTR_DESTRUCT, move |_, a| {
                seen.borrow_mut().push(format!("string-drop:{:x}", a[0]));
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(STRING_PTR_CONSTRUCT_FROM_TEXT, move |e, a| {
                seen.borrow_mut()
                    .push(format!("string-text:{:x}:{:x}", a[0], a[1]));
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(STRING_PTR_CONSTRUCT_COPY, move |e, a| {
                seen.borrow_mut()
                    .push(format!("string-copy:{:x}:{:x}", a[0], a[1]));
                e.mem.set_u32(a[0], a[1]);
                Ret::default()
            });

            let seen = Rc::clone(&log);
            e.register_double(STREAM_CONSTRUCTOR, move |_, a| {
                seen.borrow_mut().push("stream".to_string());
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(STREAM_APPEND, move |e, a| {
                let text = if a[1] < 0x2000_0000 {
                    format!("<{:x}>", a[1])
                } else {
                    String::from_utf8_lossy(&e.mem.cstr(a[1])).into_owned()
                };
                seen.borrow_mut().push(format!("text:{text}"));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(STREAM_APPEND_STRING_PTR, move |e, a| {
                let text = String::from_utf8_lossy(&e.mem.cstr(e.mem.u32(a[1]))).into_owned();
                seen.borrow_mut().push(format!("name:{text}"));
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
            let seen = Rc::clone(&log);
            e.register_double(STREAM_DESTRUCTOR, move |_, _| {
                seen.borrow_mut().push("stream-end".to_string());
                Ret::default()
            });
            let seen = Rc::clone(&log);
            e.register_double(LOGGER_SLOT, move |_, a| {
                seen.borrow_mut()
                    .push(format!("report:{:x}:{:x}:{:x}", a[1], a[2], a[5]));
                Ret::default()
            });
            let logger_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(logger_vtable + 0xc, LOGGER_SLOT);
            let logger = e.mem.alloc(0x10);
            e.mem.set_u32(logger, logger_vtable);
            e.mem.set_u32(LOGGER_GLOBAL, logger);
            let w = World { e };
            w.e.register(STRING_COMPARE, |e, a| {
                let (x, y) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
                Ret {
                    eax: u32::from(x != y),
                    ..Ret::default()
                }
            });
            install_class_doubles(w.e);

            w.e.register(GET_NAME_SLOT, |e, a| Ret {
                eax: e.mem.u32(a[0] + 0x30),
                ..Ret::default()
            });
            w.e.register(GET_CLASS_SLOT, |e, a| Ret {
                eax: e.mem.u32(a[0] + 0x34),
                ..Ret::default()
            });
            let base = w.e.mem.alloc(8);
            let base_name = text(w.e, b"Base");
            w.e.mem.set_u32(base, base_name);
            let derived = w.e.mem.alloc(8);
            let derived_name = text(w.e, b"Derived");
            w.e.mem.set_u32(derived, derived_name);
            w.e.mem.set_u32(derived + 4, base);
            let unrelated = w.e.mem.alloc(8);
            let unrelated_name = text(w.e, b"Other");
            w.e.mem.set_u32(unrelated, unrelated_name);
            let slots = [(0x10, GET_NAME_SLOT), (0x1c, GET_CLASS_SLOT)];
            let mut resources = Vec::new();
            for (name, class) in [(&b"a"[..], unrelated), (b"b", derived)] {
                let resource = object(w.e, &slots);
                let name = text(w.e, name);
                w.e.mem.set_u32(resource + 0x30, name);
                w.e.mem.set_u32(resource + 0x34, class);
                resources.push(resource);
            }
            let record = pointers(w.e, &resources, 2);
            let this = w.e.mem.alloc(0x40);
            w.e.mem.set_u32(this + 0x10, w.e.mem.u32(record));
            w.e.mem.set_u32(this + 0x14, 2);
            let name_b = text(w.e, b"b");
            let _name_a = text(w.e, b"a");
            args![
                this,
                name_b,
                derived,
                if case.word(0) == 0 {
                    0u32
                } else {
                    resources[0]
                }
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }
}
mod containers {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::resource_lookup::containers;
    fn text(e: &mut Engine, bytes: &[u8]) -> u32 {
        let block = e.mem.alloc(bytes.len() as u32 + 1);
        e.mem.set_cstr(block, bytes);
        block
    }

    const STRING_COMPARE: u32 = 0x00cb_0fa0;

    fn pointers(e: &mut Engine, items: &[u32], capacity: u32) -> u32 {
        let data = e.mem.alloc(4 * capacity.max(1));
        for (i, item) in items.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *item);
        }
        let record = e.mem.alloc(0xc);
        e.mem.set_u32(record, data);
        e.mem.set_u32(record + 4, items.len() as u32);
        e.mem.set_u32(record + 8, capacity);
        record
    }

    #[test]
    fn find_container_by_name() {
        Diff::new(entry!(
            0x00e2_dfd0,
            containers::find_container_by_name(Ptr, u32, u32) -> u32
        ))
        .goes_by_address(&[0x00cb_0fa0])
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.register(STRING_COMPARE, |e, a| {
                let (x, y) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
                Ret {
                    eax: u32::from(x != y),
                    ..Ret::default()
                }
            });
            let mut containers = Vec::new();
            for name in [&b"a"[..], b"b", b"a"] {
                let container = e.mem.alloc(0x20);
                let name = text(e, name);
                e.mem.set_u32(container + 8, name | 1);
                containers.push(container);
            }
            let record = pointers(e, &containers, 3);
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x1c, e.mem.u32(record));
            e.mem.set_u32(this + 0x20, 3);
            let a = text(e, b"a");
            let z = text(e, b"z");
            let (name, after) = match case.word(0) {
                0 => (a, 0u32),
                1 => (a, containers[0]),
                2 => (0u32, containers[0]),
                _ => (z, 0u32),
            };
            args![this, name, after].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn finish_container() {
        Diff::new(entry!(
            0x00e2_ebc0,
            containers::finish_container(Ptr, u32) -> Ptr
        ))
        .goes_by_address(&[0x00cb_0a70])
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.register_double(0x00cb_0a70, |_, a| a[0].into_ret());
            let other = e.mem.alloc(0x40);
            let child_a = e.mem.alloc(0x20);
            let child_b = e.mem.alloc(0x20);
            let children = pointers(e, &[child_a, child_b], 2);
            e.mem.set_u32(other + 0x1c, e.mem.u32(children));
            e.mem.set_u32(other + 0x20, 2);
            args![other, 0x9999u32 * case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
