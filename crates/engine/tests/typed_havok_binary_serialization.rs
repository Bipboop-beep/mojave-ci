//! Differential fixtures for Havok binary serialization.
use engine as _;
mod hkbinarytagfilewriter_agent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::binary_serialization::hkbinarytagfilewriter_agent;
    use engine_typed::havok::binary_serialization::TagfileWriter;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARCHIVE_CONSTRUCT: u32 = 0x00d6_0830;

    const ARCHIVE_DESTRUCT: u32 = 0x00d6_0590;

    const ARRAY_GROW: u32 = 0x00c9_0940;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_VALUE_AS_ARRAY: u32 = 0x00db_acd0;

    const ARRAY_VALUE_AS_INT: u32 = 0x00db_ac90;

    const ARRAY_VALUE_AS_OBJECT: u32 = 0x00db_aca0;

    const ARRAY_VALUE_AS_REAL: u32 = 0x00db_ac80;

    const ARRAY_VALUE_AS_STRING: u32 = 0x00db_ac70;

    const ARRAY_VALUE_AS_VEC: u32 = 0x00db_ac50;

    const ARRAY_VALUE_GET_TYPE: u32 = 0x00db_ac40;

    const CAPACITY_MASK: u32 = 0x3fff_ffff;

    const DATA_ARRAY_DESTRUCT: u32 = 0x00db_ab70;

    const DATA_ARRAY_ELEMENT: u32 = 0x00db_ab90;

    const DATA_ARRAY_ELEMENT_OV2: u32 = 0x00db_abb0;

    const DATA_ARRAY_GET_CLASS: u32 = 0x00db_ac20;

    const DATA_ARRAY_GET_SIZE: u32 = 0x00db_ac00;

    const DATA_ARRAY_GET_TYPE: u32 = 0x00db_ac10;

    const DATA_ARRAY_SWIZZLE_OBJECT_MEMBER: u32 = 0x00db_aea0;

    const DATA_CLASS_CONSTRUCT: u32 = 0x00db_a650;

    const DATA_CLASS_DESTRUCT: u32 = 0x00db_a660;

    const DATA_CLASS_GET_ALL_DECLARED_MEMBER_INFO: u32 = 0x00db_af10;

    const DATA_CLASS_GET_ALL_MEMBER_INFO: u32 = 0x00db_aed0;

    const DATA_CLASS_GET_NAME: u32 = 0x00db_a680;

    const DATA_CLASS_GET_NUM_DECLARED_MEMBERS: u32 = 0x00db_a6f0;

    const DATA_CLASS_GET_NUM_MEMBERS: u32 = 0x00db_a730;

    const DATA_CLASS_GET_PARENT: u32 = 0x00db_a6a0;

    const DATA_CLASS_GET_VERSION: u32 = 0x00db_a690;

    const DATA_CLASS_MEMBER_AT: u32 = 0x00db_a720;

    const DATA_CLASS_MEMBER_INDEX: u32 = 0x00db_a740;

    const DATA_OBJECT_CONSTRUCT: u32 = 0x00db_a760;

    const DATA_OBJECT_CONSTRUCT_COPY: u32 = 0x00db_a780;

    const DATA_OBJECT_DESTRUCT: u32 = 0x00db_a7f0;

    const DATA_OBJECT_GET_CLASS: u32 = 0x00db_a850;

    const DATA_OBJECT_GET_HANDLE: u32 = 0x00db_a810;

    const DATA_OBJECT_IS_NULL: u32 = 0x00db_a980;

    const DATA_OBJECT_ITERATOR_IS_VALID: u32 = 0x00db_a8c0;

    const DATA_OBJECT_ITERATOR_MEMBER: u32 = 0x00db_a8e0;

    const DATA_OBJECT_ITERATOR_NEXT: u32 = 0x00db_a8d0;

    const DATA_OBJECT_ITERATOR_START: u32 = 0x00db_a8b0;

    const DATA_OBJECT_ITERATOR_VALUE: u32 = 0x00db_a8f0;

    const DATA_OBJECT_MEMBER_VALUE: u32 = 0x00db_a890;

    const DEFAULT_OBJECT_RECORD: u32 = 0x010d_6848;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_SET: u32 = 0x00ec_61c0;

    const OBJECT_VALUE_AS_ARRAY: u32 = 0x00db_afb0;

    const OBJECT_VALUE_AS_INT: u32 = 0x00db_a990;

    const OBJECT_VALUE_AS_OBJECT: u32 = 0x00db_a9d0;

    const OBJECT_VALUE_AS_REAL: u32 = 0x00db_aa00;

    const OBJECT_VALUE_AS_STRING: u32 = 0x00db_a9c0;

    const OBJECT_VALUE_AS_VEC: u32 = 0x00db_a9a0;

    const OBJECT_VALUE_GET_TYPE: u32 = 0x00db_a920;

    const STRING_LENGTH: u32 = 0x00cb_10d0;

    const STRING_MAP_CONSTRUCT: u32 = 0x00d8_7790;

    const STRING_MAP_DESTRUCT: u32 = 0x00d8_77d0;

    const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;

    const STRING_MAP_INSERT: u32 = 0x00d8_74d0;

    const WRITE_32: u32 = 0x00d6_0940;

    const WRITE_ARRAY_FLOAT_32: u32 = 0x00d6_0b00;

    const WRITE_BYTE: u32 = 0x00d6_05d0;

    const WRITE_FLOAT_32: u32 = 0x00d6_09c0;

    const WRITE_RAW: u32 = 0x00d6_07b0;

    struct Fixture<'a> {
        e: &'a mut Engine,
        model: Shared<Model>,
        writer: u32,
    }

    impl Fixture<'_> {
        fn class(
            &mut self,
            name: &str,
            parent: u32,
            version: i32,
            members: Vec<MemberModel>,
        ) -> u32 {
            let name = self.text(name);
            let mut model = self.model.borrow_mut();
            model.classes.push(ClassModel {
                name,
                parent,
                version,
                members,
            });
            model.classes.len() as u32
        }
        fn handle(&mut self, id: u32) -> u32 {
            let block = self.e.mem.alloc(8);
            self.e.mem.set_u32(block, id);
            block
        }
        fn member(&mut self, name: &str, type_word: u32, class: u32, tuple: u32) -> MemberModel {
            MemberModel {
                name: self.text(name),
                type_word,
                class,
                tuple,
            }
        }
        fn object(&mut self, class: u32, values: Vec<Val>) -> u32 {
            let mut model = self.model.borrow_mut();
            model.objects.push(ObjectModel { class, values });
            model.objects.len() as u32
        }
        fn text(&mut self, text: &str) -> u32 {
            let block = self.e.mem.alloc(text.len() as u32 + 1);
            self.e.mem.set_cstr(block, text.as_bytes());
            block
        }
    }
    #[derive(Clone)]
    #[allow(dead_code)] // The archive doubles handle all value kinds, even when a fixture only writes objects and integers.
    enum Val {
        Int(i32),
        Real(f32),
        Text(u32),
        Object(u32),
        Array(u32),
        /// A pointer to four floats in game memory.
        Vector(u32),
    }

    #[derive(Default)]
    struct Model {
        classes: Vec<ClassModel>,
        objects: Vec<ObjectModel>,
        arrays: Vec<ArrayModel>,
    }
    impl Model {
        fn member_index(&self, object: u32, name: u32) -> u32 {
            let class = self.objects[object as usize - 1].class;
            let members = &self.classes[class as usize - 1].members;
            members.iter().position(|m| m.name == name).unwrap() as u32
        }
        fn value(&self, container: u32, index: u32, in_array: bool) -> Val {
            if in_array {
                self.arrays[container as usize - 1].elements[index as usize].clone()
            } else {
                self.objects[container as usize - 1].values[index as usize].clone()
            }
        }
    }

    type Shared<T> = Rc<RefCell<T>>;

    fn install_archive(e: &mut Engine) -> Shared<Vec<u8>> {
        let stream = Rc::new(RefCell::new(Vec::new()));
        let bytes = Rc::clone(&stream);
        e.register_double(WRITE_BYTE, move |_, a| {
            bytes.borrow_mut().push(a[1] as u8);
            Ret::default()
        });
        let raw = Rc::clone(&stream);
        e.register_double(WRITE_RAW, move |e, a| {
            let block = e.mem.bytes(a[1], a[2]);
            raw.borrow_mut().extend(block);
            Ret::default()
        });
        let words = Rc::clone(&stream);
        e.register_double(WRITE_32, move |_, a| {
            words.borrow_mut().extend(a[1].to_le_bytes());
            Ret::default()
        });
        let floats = Rc::clone(&stream);
        e.register_double(WRITE_FLOAT_32, move |_, a| {
            floats.borrow_mut().extend(a[1].to_le_bytes());
            Ret::default()
        });
        let float_array = Rc::clone(&stream);
        e.register_double(WRITE_ARRAY_FLOAT_32, move |e, a| {
            for n in 0..a[2] {
                let bits = e.mem.u32(a[1] + 4 * n);
                float_array.borrow_mut().extend(bits.to_le_bytes());
            }
            Ret::default()
        });
        stream
    }

    fn install_arrays(e: &mut Engine) {
        e.register(ARRAY_RESERVE, |e, a| {
            reallocate(e, a[1], a[2], a[3]);
            Ret::default()
        });
        e.register(ARRAY_GROW, |e, a| {
            let capacity = (e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2;
            reallocate(e, a[1], capacity.max(4), a[2]);
            Ret::default()
        });
        e.register(MEM_SET, |e, a| {
            let zeroes = vec![a[1] as u8; a[2] as usize];
            e.mem.write(a[0], &zeroes);
            Ret::default()
        });
    }

    fn install_model(e: &mut Engine, model: &Shared<Model>) {
        install_object_handles(e);
        let m = Rc::clone(model);
        e.register_double(DATA_OBJECT_GET_CLASS, move |e, a| {
            let id = e.mem.u32(a[0]);
            let class = m.borrow().objects[id as usize - 1].class;
            e.mem.set_u32(a[1], class);
            ret(a[1])
        });
        for address in [0x00db_a870, DATA_OBJECT_MEMBER_VALUE] {
            let m = Rc::clone(model);
            e.register_double(address, move |e, a| {
                let id = e.mem.u32(a[0]);
                let index = m.borrow().member_index(id, a[2]);
                e.mem.set_u32(a[1], id);
                e.mem.set_u32(a[1] + 4, index);
                ret(a[1])
            });
        }
        let m = Rc::clone(model);
        let member_count = move |e: &Engine, object: u32| -> u32 {
            let id = e.mem.u32(object);
            let model = m.borrow();
            let class = model.objects[id as usize - 1].class;
            model.classes[class as usize - 1].members.len() as u32
        };
        e.register(DATA_OBJECT_ITERATOR_START, |_, _| ret(0));
        let counter = member_count.clone();
        e.register_double(DATA_OBJECT_ITERATOR_IS_VALID, move |e, a| {
            ret(u32::from(a[1] < counter(e, a[0])))
        });
        e.register(DATA_OBJECT_ITERATOR_NEXT, |_, a| ret(a[1] + 1));
        e.register(DATA_OBJECT_ITERATOR_MEMBER, |_, a| ret(a[1]));
        e.register(DATA_OBJECT_ITERATOR_VALUE, |e, a| {
            let id = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], id);
            e.mem.set_u32(a[1] + 4, a[2]);
            ret(a[1])
        });

        for in_array in [false, true] {
            let (get_type, as_int, as_real, as_object, as_string, as_array, as_vec) = if in_array {
                (
                    ARRAY_VALUE_GET_TYPE,
                    ARRAY_VALUE_AS_INT,
                    ARRAY_VALUE_AS_REAL,
                    ARRAY_VALUE_AS_OBJECT,
                    ARRAY_VALUE_AS_STRING,
                    ARRAY_VALUE_AS_ARRAY,
                    ARRAY_VALUE_AS_VEC,
                )
            } else {
                (
                    OBJECT_VALUE_GET_TYPE,
                    OBJECT_VALUE_AS_INT,
                    OBJECT_VALUE_AS_REAL,
                    OBJECT_VALUE_AS_OBJECT,
                    OBJECT_VALUE_AS_STRING,
                    OBJECT_VALUE_AS_ARRAY,
                    OBJECT_VALUE_AS_VEC,
                )
            };
            let m = Rc::clone(model);
            e.register_double(get_type, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                let model = m.borrow();
                if in_array {
                    ret(model.arrays[container as usize - 1].kind)
                } else {
                    let class = model.objects[container as usize - 1].class;
                    ret(model.classes[class as usize - 1].members[index as usize].type_word)
                }
            });
            let m = Rc::clone(model);
            e.register_double(as_int, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                match m.borrow().value(container, index, in_array) {
                    Val::Int(number) => ret(number as u32),
                    _ => panic!("not an integer"),
                }
            });
            let m = Rc::clone(model);
            e.register_double(as_real, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                match m.borrow().value(container, index, in_array) {
                    Val::Real(real) => Ret {
                        st0: f64::from(real),
                        ..Ret::default()
                    },
                    _ => panic!("not a real"),
                }
            });
            let m = Rc::clone(model);
            e.register_double(as_string, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                match m.borrow().value(container, index, in_array) {
                    Val::Text(text) => ret(text),
                    _ => panic!("not a string"),
                }
            });
            let m = Rc::clone(model);
            e.register_double(as_object, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                match m.borrow().value(container, index, in_array) {
                    Val::Object(id) => e.mem.set_u32(a[1], id),
                    _ => panic!("not an object"),
                }
                ret(a[1])
            });
            let m = Rc::clone(model);
            e.register_double(as_array, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                match m.borrow().value(container, index, in_array) {
                    Val::Array(id) => e.mem.set_u32(a[1], id),
                    _ => panic!("not an array"),
                }
                ret(a[1])
            });
            let m = Rc::clone(model);
            e.register_double(as_vec, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                match m.borrow().value(container, index, in_array) {
                    Val::Vector(pointer) => ret(pointer),
                    _ => panic!("not a vector"),
                }
            });
        }

        e.register(DATA_CLASS_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            ret(a[0])
        });
        e.register(DATA_CLASS_DESTRUCT, |_, _| Ret::default());
        let m = Rc::clone(model);
        e.register_double(DATA_CLASS_GET_NAME, move |e, a| {
            let id = e.mem.u32(a[0]);
            ret(m.borrow().classes[id as usize - 1].name)
        });
        let m = Rc::clone(model);
        e.register_double(DATA_CLASS_GET_VERSION, move |e, a| {
            let id = e.mem.u32(a[0]);
            ret(m.borrow().classes[id as usize - 1].version as u32)
        });
        let m = Rc::clone(model);
        e.register_double(DATA_CLASS_GET_PARENT, move |e, a| {
            let id = e.mem.u32(a[0]);
            let parent = m.borrow().classes[id as usize - 1].parent;
            e.mem.set_u32(a[1], parent);
            ret(a[1])
        });
        for address in [
            DATA_CLASS_GET_NUM_DECLARED_MEMBERS,
            DATA_CLASS_GET_NUM_MEMBERS,
        ] {
            let m = Rc::clone(model);
            e.register_double(address, move |e, a| {
                let id = e.mem.u32(a[0]);
                ret(m.borrow().classes[id as usize - 1].members.len() as u32)
            });
        }
        for address in [
            DATA_CLASS_GET_ALL_DECLARED_MEMBER_INFO,
            DATA_CLASS_GET_ALL_MEMBER_INFO,
        ] {
            let m = Rc::clone(model);
            e.register_double(address, move |e, a| {
                let id = e.mem.u32(a[0]);
                let data = e.mem.u32(a[1]);
                let model = m.borrow();
                for (n, member) in model.classes[id as usize - 1].members.iter().enumerate() {
                    put_member_info(e, member, data + 0x14 * n as u32);
                }
                Ret::default()
            });
        }
        let m = Rc::clone(model);
        e.register_double(DATA_CLASS_MEMBER_AT, move |e, a| {
            let id = e.mem.u32(a[0]);
            let model = m.borrow();
            put_member_info(
                e,
                &model.classes[id as usize - 1].members[a[1] as usize],
                a[2],
            );
            Ret::default()
        });
        e.register(DATA_CLASS_MEMBER_INDEX, |_, a| ret(a[1]));

        let m = Rc::clone(model);
        e.register_double(DATA_ARRAY_GET_SIZE, move |e, a| {
            let id = e.mem.u32(a[0]);
            ret(m.borrow().arrays[id as usize - 1].elements.len() as u32)
        });
        let m = Rc::clone(model);
        e.register_double(DATA_ARRAY_GET_TYPE, move |e, a| {
            let id = e.mem.u32(a[0]);
            ret(m.borrow().arrays[id as usize - 1].kind)
        });
        let m = Rc::clone(model);
        e.register_double(DATA_ARRAY_GET_CLASS, move |e, a| {
            let id = e.mem.u32(a[0]);
            let class = m.borrow().arrays[id as usize - 1].class;
            e.mem.set_u32(a[1], class);
            ret(a[1])
        });
        e.register(DATA_ARRAY_DESTRUCT, |_, _| Ret::default());
        for address in [DATA_ARRAY_ELEMENT, DATA_ARRAY_ELEMENT_OV2] {
            e.register(address, |e, a| {
                let id = e.mem.u32(a[0]);
                e.mem.set_u32(a[1], id);
                e.mem.set_u32(a[1] + 4, a[2]);
                ret(a[1])
            });
        }

        let m = Rc::clone(model);
        e.register_double(DATA_ARRAY_SWIZZLE_OBJECT_MEMBER, move |e, a| {
            let id = e.mem.u32(a[0]);
            let mut model = m.borrow_mut();
            let mut elements = Vec::new();
            let mut kind = 0;
            for element in model.arrays[id as usize - 1].elements.clone() {
                let Val::Object(object) = element else {
                    panic!("not an object")
                };
                let index = model.member_index(object, a[2]);
                let class = model.objects[object as usize - 1].class;
                kind = model.classes[class as usize - 1].members[index as usize].type_word;
                elements.push(model.objects[object as usize - 1].values[index as usize].clone());
            }
            model.arrays.push(ArrayModel {
                kind,
                class: 0,
                elements,
            });
            e.mem.set_u32(a[1], model.arrays.len() as u32);
            ret(a[1])
        });
    }

    fn install_router(e: &mut Engine) -> (u32, u32) {
        let mut objects = [0u32; 2];
        for (n, base) in [ALLOCATOR_GROWTH, ALLOCATOR_BLOCKS].into_iter().enumerate() {
            let vtable = e.mem.alloc(0x20);
            for slot in [4u32, 8, 0xc, 0x10] {
                e.mem.set_u32(vtable + slot, base + slot);
            }
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, vtable);
            objects[n] = object;
            e.register(base + 4, |e, a| ret(e.mem.alloc(a[1])));
            e.register(base + 8, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(base + 0xc, |e, a| {
                let size = e.mem.u32(a[1]);
                ret(e.mem.alloc(size))
            });
            e.register(base + 0x10, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
        }
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0xc, objects[0]);
        e.mem.set_u32(router + 0x10, objects[1]);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
        (objects[0], objects[1])
    }

    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    const ALLOCATOR_BLOCKS: u32 = 0x0900_0200;

    const ALLOCATOR_GROWTH: u32 = 0x0900_0100;

    struct ArrayModel {
        kind: u32,
        class: u32,
        elements: Vec<Val>,
    }

    struct ClassModel {
        name: u32,
        parent: u32,
        version: i32,
        members: Vec<MemberModel>,
    }

    struct ObjectModel {
        class: u32,
        values: Vec<Val>,
    }

    fn install_object_handles(e: &mut Engine) {
        e.register(DATA_OBJECT_IS_NULL, |e, a| {
            ret(u32::from(e.mem.u32(a[0]) == 0))
        });
        e.register(DATA_OBJECT_GET_HANDLE, |e, a| {
            let implementation = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], implementation);
            e.mem.set_u32(a[1] + 4, 0);
            ret(a[1])
        });
        e.register(DATA_OBJECT_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            ret(a[0])
        });
        e.register(DATA_OBJECT_CONSTRUCT_COPY, |e, a| {
            let implementation = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], implementation);
            ret(a[0])
        });
        e.register(DATA_OBJECT_DESTRUCT, |_, _| Ret::default());
    }

    fn put_member_info(e: &mut Engine, member: &MemberModel, record: u32) {
        e.mem.set_u32(record, member.name);
        e.mem.set_u32(record + 8, member.type_word);
        e.mem.set_u32(record + 0xc, member.class);
        e.mem.set_u32(record + 0x10, member.tuple);
    }

    fn reallocate(e: &mut Engine, array: u32, capacity: u32, element_size: u32) {
        let old = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        let data = e.mem.alloc(capacity * element_size);
        if old != 0 {
            let bytes = e.mem.bytes(old, size * element_size);
            e.mem.write(data, &bytes);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
    }

    struct MemberModel {
        name: u32,
        type_word: u32,
        class: u32,
        tuple: u32,
    }

    #[test]
    fn writer_write_class() {
        Diff::new(entry!(
            0x00db_f1a0,
            hkbinarytagfilewriter_agent::writer_write_class(Ptr<TagfileWriter>, Ptr) -> i32
        ))
        .goes_by_address(&[
            0x00db_a680,
            0x00d8_7800,
            0x00db_a6a0,
            0x00db_a660,
            0x00db_a6f0,
            0x00c8_5750,
            0x00db_af10,
            0x00db_e790,
            0x00db_ed30,
            0x00db_a690,
            0x00db_a650,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0101_1000, 0x1000);
            e.map(0x010d_6000, 0x1000);

            install_router(e);
            install_arrays(e);
            let stream = install_archive(e);
            let model: Shared<Model> = Rc::new(RefCell::new(Model::default()));
            install_model(e, &model);

            let numbers: Shared<std::collections::HashMap<(u32, u32), u32>> =
                Rc::new(RefCell::new(std::collections::HashMap::new()));
            let lookup = Rc::clone(&numbers);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                ret(lookup.borrow().get(&(a[0], a[1])).copied().unwrap_or(a[2]))
            });
            let insert = Rc::clone(&numbers);
            e.register_double(STRING_MAP_INSERT, move |e, a| {
                insert.borrow_mut().insert((a[0], a[1]), a[2]);
                let count = e.mem.u32(a[0] + 4);
                e.mem.set_u32(a[0] + 4, count + 1);
                Ret::default()
            });
            e.register(STRING_MAP_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0] + 4, 0);
                ret(a[0])
            });
            e.register(STRING_MAP_DESTRUCT, |_, _| Ret::default());
            e.register(ARCHIVE_CONSTRUCT, |_, a| ret(a[0]));
            e.register(ARCHIVE_DESTRUCT, |_, _| Ret::default());
            e.register(STRING_LENGTH, |e, a| ret(e.mem.cstr(a[0]).len() as u32));
            for (n, value) in [0u32, 0xffff_ffff, 0xffff_ffff, 1, 0, 0]
                .into_iter()
                .enumerate()
            {
                e.set_global(DEFAULT_OBJECT_RECORD + 4 * n as u32, value);
            }
            let stream_object = e.mem.alloc(8);
            let writer = e.mem.alloc(0x74);
            e.call(0x00dc_0500, &args![writer, stream_object, 0u32]);

            stream.borrow_mut().clear();
            let mut f = Fixture { e, model, writer };
            let parent = f.class("A", 0, 1, vec![]);
            let x = f.member("x", 1, 0, 0);
            let o = f.member("o", 8, parent, 0);
            let t = f.member("t", 0x21, 0, 4);
            let child = f.class("B", parent, 3 + case.word(0) as i32, vec![x, o, t]);
            let handle = f.handle(child);
            args![f.writer, handle].to_vec()
        })
        .goes_by_address(&[0x00db_f1a0, 0x00d8_74d0])
        .run()
        .assert_same();
    }

    #[test]
    fn an_object_met_twice_is_numbered_and_then_referred_to() {
        Diff::new(entry!(
            0x00db_f450,
            hkbinarytagfilewriter_agent::an_object_met_twice_is_numbered_and_then_referred_to(
                Ptr<TagfileWriter>,
                Ptr,
                u32,
            )
        ))
        .goes_by_address(&[
            0x00db_edd0,
            0x00db_a980,
            0x00db_a810,
            0x00db_e8c0,
            0x00c8_5750,
            0x00db_e810,
            0x00c9_0940,
            0x00db_a850,
            0x00db_f1a0,
            0x00db_a730,
            0x00db_a8b0,
            0x00db_a8c0,
            0x00db_a8f0,
            0x00db_a8e0,
            0x00db_a740,
            0x00db_a920,
            0x00db_a9d0,
            0x00db_a8d0,
            0x00c9_08c0,
            0x00db_f0d0,
            0x00db_a660,
            0x00db_a7f0,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0101_1000, 0x1000);
            e.map(0x010d_6000, 0x1000);

            install_router(e);
            install_arrays(e);
            let stream = install_archive(e);
            let model: Shared<Model> = Rc::new(RefCell::new(Model::default()));
            install_model(e, &model);

            let numbers: Shared<std::collections::HashMap<(u32, u32), u32>> =
                Rc::new(RefCell::new(std::collections::HashMap::new()));
            let lookup = Rc::clone(&numbers);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                ret(lookup.borrow().get(&(a[0], a[1])).copied().unwrap_or(a[2]))
            });
            let insert = Rc::clone(&numbers);
            e.register_double(STRING_MAP_INSERT, move |e, a| {
                insert.borrow_mut().insert((a[0], a[1]), a[2]);
                let count = e.mem.u32(a[0] + 4);
                e.mem.set_u32(a[0] + 4, count + 1);
                Ret::default()
            });
            e.register(STRING_MAP_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0] + 4, 0);
                ret(a[0])
            });
            e.register(STRING_MAP_DESTRUCT, |_, _| Ret::default());
            e.register(ARCHIVE_CONSTRUCT, |_, a| ret(a[0]));
            e.register(ARCHIVE_DESTRUCT, |_, _| Ret::default());
            e.register(STRING_LENGTH, |e, a| ret(e.mem.cstr(a[0]).len() as u32));
            for (n, value) in [0u32, 0xffff_ffff, 0xffff_ffff, 1, 0, 0]
                .into_iter()
                .enumerate()
            {
                e.set_global(DEFAULT_OBJECT_RECORD + 4 * n as u32, value);
            }
            let stream_object = e.mem.alloc(8);
            let writer = e.mem.alloc(0x74);
            e.call(0x00dc_0500, &args![writer, stream_object, 0u32]);

            stream.borrow_mut().clear();
            let mut f = Fixture { e, model, writer };
            let v = f.member("v", 1, 0, 0);
            let leaf_class = f.class("K", 0, 1, vec![v]);
            let a = f.member("a", 8, leaf_class, 0);
            let b = f.member("b", 8, leaf_class, 0);
            let parent_class = f.class("P", 0, 1, vec![a, b]);
            let leaf = f.object(leaf_class, vec![Val::Int(7 + case.word(0) as i32)]);
            let parent = f.object(parent_class, vec![Val::Object(leaf), Val::Object(leaf)]);
            let handle = f.handle(parent);
            let writer = f.writer;

            args![writer, handle, 0u32].to_vec()
        })
        .goes_by_address(&[0x00db_ef20, 0x00db_e980, 0x00db_f450])
        .run()
        .assert_same();
    }

    #[test]
    fn writer_write_object() {
        Diff::new(entry!(
            0x00dc_00b0,
            hkbinarytagfilewriter_agent::writer_write_object(Ptr<TagfileWriter>, Ptr)
        ))
        .goes_by_address(&[
            0x00db_ebe0,
            0x00db_a980,
            0x00db_a810,
            0x00db_e8c0,
            0x00db_a850,
            0x00db_f1a0,
            0x00db_e790,
            0x00db_a730,
            0x00d6_07b0,
            0x00db_efc0,
            0x00c8_5750,
            0x00db_aed0,
            0x00db_a890,
            0x00db_a660,
            0x00db_a7f0,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0101_1000, 0x1000);
            e.map(0x010d_6000, 0x1000);

            install_router(e);
            install_arrays(e);
            let stream = install_archive(e);
            let model: Shared<Model> = Rc::new(RefCell::new(Model::default()));
            install_model(e, &model);

            let numbers: Shared<std::collections::HashMap<(u32, u32), u32>> =
                Rc::new(RefCell::new(std::collections::HashMap::new()));
            let lookup = Rc::clone(&numbers);
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| {
                ret(lookup.borrow().get(&(a[0], a[1])).copied().unwrap_or(a[2]))
            });
            let insert = Rc::clone(&numbers);
            e.register_double(STRING_MAP_INSERT, move |e, a| {
                insert.borrow_mut().insert((a[0], a[1]), a[2]);
                let count = e.mem.u32(a[0] + 4);
                e.mem.set_u32(a[0] + 4, count + 1);
                Ret::default()
            });
            e.register(STRING_MAP_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0] + 4, 0);
                ret(a[0])
            });
            e.register(STRING_MAP_DESTRUCT, |_, _| Ret::default());
            e.register(ARCHIVE_CONSTRUCT, |_, a| ret(a[0]));
            e.register(ARCHIVE_DESTRUCT, |_, _| Ret::default());
            e.register(STRING_LENGTH, |e, a| ret(e.mem.cstr(a[0]).len() as u32));
            for (n, value) in [0u32, 0xffff_ffff, 0xffff_ffff, 1, 0, 0]
                .into_iter()
                .enumerate()
            {
                e.set_global(DEFAULT_OBJECT_RECORD + 4 * n as u32, value);
            }
            let stream_object = e.mem.alloc(8);
            let writer = e.mem.alloc(0x74);
            e.call(0x00dc_0500, &args![writer, stream_object, 0u32]);

            stream.borrow_mut().clear();
            let mut f = Fixture { e, model, writer };
            let v = f.member("v", 1, 0, 0);
            let leaf_class = f.class("K", 0, 1, vec![v]);
            let a = f.member("a", 8, leaf_class, 0);
            let b = f.member("b", 8, leaf_class, 0);
            let parent_class = f.class("P", 0, 1, vec![a, b]);
            let leaf = f.object(leaf_class, vec![Val::Int(7 + case.word(0) as i32)]);
            let parent = f.object(parent_class, vec![Val::Object(leaf), Val::Object(leaf)]);
            let handle = f.handle(parent);
            let writer = f.writer;

            f.e.call(0x00db_f450, &args![writer, handle, 0u32]);

            let index =
                f.e.call(
                    0x00db_e8c0,
                    &args![writer + 0x34, leaf, 0u32, 0xffff_ffffu32],
                )
                .u32();
            let records = f.e.mem.u32(writer + 0x4c);

            let _record = records + 0x18 * index;

            args![writer, handle].to_vec()
        })
        .goes_by_address(&[0x00db_ef20, 0x00db_fef0])
        .run()
        .assert_same();
    }
}
mod hkbinarytagfilewriter_callback {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::binary_serialization::hkbinarytagfilewriter_callback;
    use std::cell::RefCell;
    use std::rc::Rc;
    const WRITE_BYTE: u32 = 0x00d6_05d0;

    #[test]
    fn varint_bytes() {
        Diff::new(entry!(
            0x00db_e790,
            hkbinarytagfilewriter_callback::varint_bytes(Ptr, u32, i32)
        ))
        .goes_by_address(&[0x00d6_05d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let low: u32 = 0;
            let high: i32 = 0;
            e.map(0x0101_1000, 0x1000);
            e.map(0x010d_6000, 0x1000);

            let log = Rc::new(RefCell::new(Vec::new()));
            let inner = Rc::clone(&log);
            e.register_double(WRITE_BYTE, move |_, a| {
                inner.borrow_mut().push(a[1]);
                Ret::default()
            });
            args![0x1000u32 + case.word(0), low, high].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkbinarypackfilewriter_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::binary_serialization::hkbinarypackfilewriter_dispatch;
    fn nothing(e: &mut Engine, addresses: &[u32]) {
        for address in addresses {
            e.register_double(*address, |_, _| Ret::default());
        }
    }

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const PLATFORM_WRITER_DESTRUCT: u32 = 0x00e0_2c70;

    const RELOCATION_INFO_DESTRUCT: u32 = 0x00e0_28e0;

    const STRING_MAP_DESTRUCT: u32 = 0x00d8_77d0;

    fn router(e: &mut Engine) -> u32 {
        let allocator = object_with_slots(e, &[(0x10, ALLOCATOR_FREE)]);
        let block = e.mem.alloc(0x20);
        e.mem.set_u32(block + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: block,
            ..Ret::default()
        });
        nothing(e, &[ALLOCATOR_FREE]);
        allocator
    }

    fn set_array(e: &mut Engine, array: u32, data: u32, size: u32, capacity: u32) {
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, size);
        e.mem.set_u32(array + 8, capacity);
    }

    const ALLOCATOR_FREE: u32 = 0x0900_0110;

    fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }

    #[test]
    fn save_context_destructor() {
        Diff::new(entry!(
            0x00db_d910,
            hkbinarypackfilewriter_dispatch::save_context_destructor(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00d8_77d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _allocator = router(e);
            nothing(
                e,
                &[
                    RELOCATION_INFO_DESTRUCT,
                    STRING_MAP_DESTRUCT,
                    PLATFORM_WRITER_DESTRUCT,
                ],
            );
            let this = e.mem.alloc(0x60);
            let infos = e.mem.alloc(0x68);
            let entries = e.mem.alloc(16);
            let sections = e.mem.alloc(0x60);
            set_array(e, this + 0x40, infos, 2, 2);
            set_array(e, this + 0x10, entries, 2, 2);
            set_array(e, this + 4, sections, 2 - case.word(0), 2);
            args![this].to_vec()
        })
        .goes_by_address(&[0x00e0_28e0, 0x00e0_2c70])
        .run()
        .assert_same();
    }
}
mod hkbinarytagfilewriter_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::binary_serialization::hkbinarytagfilewriter_dispatch;
    use engine_typed::havok::binary_serialization::HkArrayBase;
    use engine_typed::havok::binary_serialization::HkMapBase;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn install_router(e: &mut Engine) -> (u32, u32) {
        let mut objects = [0u32; 2];
        for (n, base) in [ALLOCATOR_GROWTH, ALLOCATOR_BLOCKS].into_iter().enumerate() {
            let vtable = e.mem.alloc(0x20);
            for slot in [4u32, 8, 0xc, 0x10] {
                e.mem.set_u32(vtable + slot, base + slot);
            }
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, vtable);
            objects[n] = object;
            e.register(base + 4, |e, a| ret(e.mem.alloc(a[1])));
            e.register(base + 8, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(base + 0xc, |e, a| {
                let size = e.mem.u32(a[1]);
                ret(e.mem.alloc(size))
            });
            e.register(base + 0x10, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
        }
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0xc, objects[0]);
        e.mem.set_u32(router + 0x10, objects[1]);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
        (objects[0], objects[1])
    }

    fn new_map(e: &mut Engine) -> u32 {
        let map = e.mem.alloc(12);
        e.mem.set_i32(map + 8, -1);
        map
    }

    const ALLOCATOR_BLOCKS: u32 = 0x0900_0200;

    const ALLOCATOR_GROWTH: u32 = 0x0900_0100;

    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    const ARRAY_GROW: u32 = 0x00c9_0940;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const CAPACITY_MASK: u32 = 0x3fff_ffff;

    const MEM_SET: u32 = 0x00ec_61c0;

    fn install_arrays(e: &mut Engine) {
        e.register(ARRAY_RESERVE, |e, a| {
            reallocate(e, a[1], a[2], a[3]);
            Ret::default()
        });
        e.register(ARRAY_GROW, |e, a| {
            let capacity = (e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2;
            reallocate(e, a[1], capacity.max(4), a[2]);
            Ret::default()
        });
        e.register(MEM_SET, |e, a| {
            let zeroes = vec![a[1] as u8; a[2] as usize];
            e.mem.write(a[0], &zeroes);
            Ret::default()
        });
    }

    fn reallocate(e: &mut Engine, array: u32, capacity: u32, element_size: u32) {
        let old = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        let data = e.mem.alloc(capacity * element_size);
        if old != 0 {
            let bytes = e.mem.bytes(old, size * element_size);
            e.mem.write(data, &bytes);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
    }

    fn flag_array(e: &mut Engine, flags: &[u8]) -> u32 {
        let array = e.mem.alloc(12);
        e.call(0x00db_ef20, &args![array, flags.len() as i32]);
        let data = e.mem.u32(array);
        e.mem.write(data, flags);
        array
    }

    #[test]
    fn hk_map_base_get_with_default() {
        Diff::new(entry!(
            0x00db_e8c0,
            hkbinarytagfilewriter_dispatch::hk_map_base_get_with_default(
                Ptr<HkMapBase>,
                u32,
                u32,
                u32,
            ) -> u32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .inputs(&[engine_core::typed::diff::Input::Of(&[1, 2, 3, 4, 5])])
        .setup(|e, c| {
            e.map(0x0101_1000, 0x1000);
            e.map(0x010d_6000, 0x1000);

            let (_, blocks) = install_router(e);
            let map = new_map(e);

            for high in 1..=4u32 {
                e.call(0x00db_e810, &args![map, blocks, 0x100u32, high, high * 10]);
            }
            assert_eq!(e.mem.i32(map + 8), 7);
            let _old = e.mem.u32(map);
            e.call(0x00db_e810, &args![map, blocks, 0x100u32, 5u32, 50u32]);
            assert_eq!(e.mem.i32(map + 8), 15);
            assert_eq!(e.mem.u32(map + 4), 5);
            args![map, 0x100u32, c.word(0), 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn clear_empties_every_slot_and_keeps_the_not_owned_flag() {
        Diff::new(entry!(0x00db_e920, hkbinarytagfilewriter_dispatch::clear_empties_every_slot_and_keeps_the_not_owned_flag(Ptr<HkMapBase>)))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0101_1000, 0x1000);
                e.map(0x010d_6000, 0x1000);

                let (_, blocks) = install_router(e);
                let map = new_map(e);
                e.call(0x00db_e810, &args![map, blocks, 0x100u32, 1u32, 11u32]);
                let _table = e.mem.u32(map);
                e.mem.set_u32(map + 4, 0x8000_0001+case.word(0));
                args![map].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn writer_member_write_flags_constructor() {
        Diff::new(entry!(
            0x00db_ef20,
            hkbinarytagfilewriter_dispatch::writer_member_write_flags_constructor(
                Ptr<HkArrayBase>,
                i32,
            )
                -> Ptr<
                HkArrayBase,
            >
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0101_1000, 0x1000);
            e.map(0x010d_6000, 0x1000);

            install_router(e);
            install_arrays(e);
            let flags = e.mem.alloc(12);
            args![flags, 10i32 - case.word(0) as i32].to_vec()
        })
        .goes_by_address(&[0x00ec_61c0])
        .run()
        .assert_same();
    }

    #[test]
    fn writer_member_write_flags_from_bytes() {
        Diff::new(entry!(
            0x00db_efc0,
            hkbinarytagfilewriter_dispatch::writer_member_write_flags_from_bytes(
                Ptr<HkArrayBase>,
                u32,
                i32,
            )
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0101_1000, 0x1000);
            e.map(0x010d_6000, 0x1000);

            install_router(e);
            install_arrays(e);
            let array = flag_array(e, &[0; 10]);
            let source = e.mem.alloc(8);
            e.mem.write(source, &[0xa5, 0xff]);
            args![array, source, 2i32 - case.word(0) as i32].to_vec()
        })
        .goes_by_address(&[0x00ec_61c0])
        .run()
        .assert_same();
    }
}
mod hkbasetypes_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::binary_serialization::hkbasetypes_geometry;
    use engine_typed::havok::HAVOK;
    fn table_entry(index: u32) -> u32 {
        0x3c23_d70a + ENTRY_STEP * index
    }

    const ENTRY_STEP: u32 = 0xe_69eb;

    #[test]
    fn hk_ufloat8_operator_assign() {
        Diff::new(
            entry!(0x00ca_9360, hkbasetypes_geometry::hk_ufloat8_operator_assign(u32, u32) -> u32),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x010c_7000, 0x2000);
            for index in 0..256u32 {
                e.mem.set_u32(0x010c_7948 + 4 * index, table_entry(index));
            }

            let (bits,) = (0x3c23_d709,);

            let this = e.mem.alloc(8);
            let value = e.mem.alloc(4);
            e.mem.set_u32(value, bits);
            e.mem.set_u8(this, 0x77 + case.word(0) as u8);
            args![this, value].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkbinarytagfilereader_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::binary_serialization::hkbinarytagfilereader_geometry;
    use std::cell::RefCell;
    use std::rc::Rc;
    const READ_ARRAY: u32 = 0x00dd_8fe0;

    const READ_RAW: u32 = 0x00dd_90d0;

    const SHIFT_LEFT_64: u32 = 0x00ec_7810;

    fn allshl_double(e: &mut Engine) {
        e.register(SHIFT_LEFT_64, |_, a| {
            let value = u64::from(a[0]) | (u64::from(a[1]) << 32);
            let count = a[2] as u8;
            (if count >= 0x40 { 0 } else { value << count }).into_ret()
        });
    }

    #[derive(Default)]
    struct Stream(Vec<u8>);
    impl Stream {
        /// A variable-length integer: the sign in bit 0 and six value bits in bits 1 to 6 of
        /// the first byte, seven more value bits in each following byte, bit 7 of a byte
        /// saying that another byte follows.
        fn int(mut self, value: i64) -> Self {
            let mut magnitude = value.unsigned_abs();
            let mut bytes = vec![(((magnitude & 0x3f) << 1) as u8) | u8::from(value < 0)];
            magnitude >>= 6;
            while magnitude != 0 {
                let last = bytes.len() - 1;
                bytes[last] |= 0x80;
                bytes.push((magnitude & 0x7f) as u8);
                magnitude >>= 7;
            }
            self.0.extend(bytes);
            self
        }
    }

    fn feed(e: &mut Engine, stream: Stream) -> Input {
        let input: Input = Rc::new(RefCell::new(stream.0.into_iter().collect()));
        let reads = Rc::clone(&input);
        e.register_double(READ_ARRAY, move |e, a| {
            for i in 0..a[2].wrapping_mul(a[3]) {
                let byte = reads.borrow_mut().pop_front().expect("the input is empty");
                e.mem.set_u8(a[1] + i, byte);
            }
            Ret::default()
        });
        let raw = Rc::clone(&input);
        e.register_double(READ_RAW, move |e, a| {
            for i in 0..a[2] {
                let byte = raw.borrow_mut().pop_front().expect("the input is empty");
                e.mem.set_u8(a[1] + i, byte);
            }
            Ret::default()
        });
        input
    }

    type Input = Rc<RefCell<std::collections::VecDeque<u8>>>;

    #[test]
    fn read_int_64() {
        Diff::new(entry!(0x00dc_5c80, hkbinarytagfilereader_geometry::read_int_64(u32) -> u64))
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                allshl_double(e);
                let this = e.mem.alloc(0x40);
                let values = [
                    case.word(0) as i64,
                    5,
                    -5,
                    1 << 31,
                    1 << 40,
                    -(1 << 40),
                    0x1234_5678_9abc_def0,
                    i64::MAX,
                    i64::MIN,
                    -1,
                ];
                let value = values[0];
                let _input = feed(e, Stream::default().int(value));
                args![this].to_vec()
            })
            .goes_by_address(&[0x00dd_8fe0])
            .run()
            .assert_same();
    }
}
mod hkbinarytagfilewriter_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::binary_serialization::hkbinarytagfilewriter_geometry;
    use engine_typed::havok::binary_serialization::MemberInfo;
    use engine_typed::havok::binary_serialization::TagfileWriter;
    #[test]
    fn writer_write_binary_value() {
        Diff::new(entry!(
            0x00db_fef0,
            hkbinarytagfilewriter_geometry::writer_write_binary_value(
                Ptr<TagfileWriter>,
                Ptr,
                Ptr<MemberInfo>,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let writer = e.mem.alloc(0x80);
            let object = e.mem.alloc(16);
            let index = case.word(0);
            let member_class = 0u32;
            e.register_double(0x00db_a920, |_, _| Ret {
                eax: 1,
                ..Ret::default()
            });
            e.register_double(0x00db_a990, |_, _| Ret {
                eax: 0x1234_5607,
                ..Ret::default()
            });
            e.register_double(0x00d6_05d0, |e, a| {
                e.mem.set_u8(a[0], a[1].to_le_bytes()[0]);
                Ret::default()
            });
            let value = e.mem.alloc(8);
            e.mem.set_u32(value, object);
            e.mem.set_u32(value + 4, index);
            let member = e.mem.alloc(0x14);
            e.mem.set_u32(member + 0xc, member_class);
            args![writer, value, member].to_vec()
        })
        .goes_by_address(&[0x00db_a920, 0x00db_a990, 0x00d6_05d0])
        .run()
        .assert_same();
    }
}
mod hkbasesystem_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::binary_serialization::hkbasesystem_group;
    use engine_typed::havok::HAVOK;
    use std::cell::Cell;
    use std::cell::RefCell;
    use std::rc::Rc;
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

    type Log = crate::Observations<(u32, Vec<u32>)>;

    const API_GET_SYSTEM_INFO: u32 = 0x00fd_f0f8;

    const ARRAY_GROW: u32 = 0x00c9_0940;

    const SINGLETON_LIST: u32 = 0x0126_8790;

    fn install_grow(e: &mut Engine, log: &Log, buffer: u32, capacity: u32) {
        let log = Rc::clone(log);
        e.register_double(ARRAY_GROW, move |e, a| {
            log.borrow_mut().push((ARRAY_GROW, a.to_vec()));
            let array = a[1];
            let old = e.mem.u32(array);
            let size = e.mem.u32(array + 4);
            for word in 0..size {
                let value = e.mem.u32(old + word * 4);
                e.mem.set_u32(buffer + word * 4, value);
            }
            e.mem.set_u32(array, buffer);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
    }

    fn install_router(e: &mut Engine, log: &Log, blocks: Vec<u32>) -> (u32, u32, u32) {
        let heap_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(heap_vtable + 4, HEAP_ALLOCATE);
        e.mem.set_u32(heap_vtable + 0x10, HEAP_FREE);
        let small_vtable = e.mem.alloc(0x20);
        e.mem.set_u32(small_vtable + 4, SMALL_ALLOCATE);
        e.mem.set_u32(small_vtable + 0x10, SMALL_FREE);
        let heap = e.mem.alloc(8);
        e.mem.set_u32(heap, heap_vtable);
        let small = e.mem.alloc(8);
        e.mem.set_u32(small, small_vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0xc, heap);
        e.mem.set_u32(router + 0x10, small);
        double(e, log, MEMORY_ROUTER, router);
        double(e, log, HEAP_FREE, 0);
        double(e, log, SMALL_FREE, 0);
        let next = Cell::new(0usize);
        let allocate_log = Rc::clone(log);
        e.register_double(SMALL_ALLOCATE, move |_, a| {
            allocate_log.borrow_mut().push((SMALL_ALLOCATE, a.to_vec()));
            let block = blocks[next.get()];
            next.set(next.get() + 1);
            Ret {
                eax: block,
                ..Ret::default()
            }
        });
        (router, heap, small)
    }

    fn link(e: &mut Engine, nodes: &[u32]) {
        e.mem
            .set_u32(SINGLETON_LIST, nodes.first().copied().unwrap_or(0));
        for pair in nodes.windows(2) {
            e.mem.set_u32(pair[0] + 8, pair[1]);
        }
    }

    fn node(e: &mut Engine, creator: u32, slot: u32) -> u32 {
        let node = e.mem.alloc(0x10);
        e.mem.set_u32(node + 4, creator);
        e.mem.set_u32(node + 0xc, slot);
        node
    }

    const HEAP_ALLOCATE: u32 = 0x0900_0104;

    const HEAP_FREE: u32 = 0x0900_0110;

    const SMALL_ALLOCATE: u32 = 0x0900_0204;

    const SMALL_FREE: u32 = 0x0900_0210;

    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const REMOVE_REFERENCE_UNCHECKED: u32 = 0x00c9_03b0;

    const LIST_DIRECTORY_POINTER: u32 = 0x011b_3dbc;

    const VCALL_THIS: u32 = 0x7777_0000;

    const BUFFERED_READER_CONSTRUCT: u32 = 0x00d2_bc30;

    const OPEN_FILE_POINTER: u32 = 0x011b_3dc0;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const STDIO_READER_CONSTRUCT: u32 = 0x00d2_bd60;

    fn install_stream(e: &mut Engine, log: &Log, construct: u32, answer: u8) -> u32 {
        e.mem.set_u32(OPEN_FILE_POINTER, 0x0900_0c01);
        double(e, log, 0x0900_0c01, 0x7777);
        let flag = e.mem.alloc(4);
        e.mem.set_u8(flag, answer);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0x18, 0x0900_0c18);
        let stream = e.mem.alloc(0x10);
        e.mem.set_u32(stream, vtable);
        double(e, log, construct, stream);
        double(e, log, 0x0900_0c18, flag);
        double(e, log, REMOVE_REFERENCE, 0);
        stream
    }

    const BUFFERED_WRITER_CONSTRUCT: u32 = 0x00d2_7460;

    const STDIO_WRITER_CONSTRUCT: u32 = 0x00d2_bf70;

    #[test]
    fn processors() {
        Diff::new(entry!(0x00cb_b960, hkbasesystem_group::processors(u32)))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                let count: u32 = 2;
                e.map(0x0100_0000, 0x0030_0000);

                e.register_double(API_GET_SYSTEM_INFO, move |e, a| {
                    e.mem.set_u32(a[0] + 0x14, count);
                    Ret::default()
                });
                let result = e.mem.alloc(4);
                e.mem.set_u32(result, case.word(0));
                args![result].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn creating_the_singletons_retries_the_failed_ones_and_relinks_them_at_the_end() {
        Diff::new(entry!(0x00cb_b9f0, hkbasesystem_group::creating_the_singletons_retries_the_failed_ones_and_relinks_them_at_the_end())).goes_by_address(&[0x00c8_5750,0x00c9_0940]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        let log = Rc::new(RefCell::new(Vec::new()));
        let (_router, _heap, _small) = install_router(e, &log, vec![]);
        let slots = e.mem.alloc(0x10);
        let (slot_a, slot_b, slot_c) = (slots, slots + 4, slots + 8);
        e.mem.set_u32(slot_c, 0x333);
        let a = node(e, 0x0900_0a01, slot_a);
        let b = node(e, 0x0900_0b01, slot_b);
        let c = node(e, 0x0900_0c01, slot_c);

        let d = node(e, 0, slots + 12);
        link(e, &[a, b, c, d]);
        double(e, &log, 0x0900_0a01, 0x111);
        let tries = Rc::new(Cell::new(0u32));
        let counted = Rc::clone(&tries);
        e.register_double(0x0900_0b01, move |_, _| {
            counted.set(counted.get() + 1);
            Ret {
                eax: if counted.get() == 1 { 0 } else { 0x222 },
                ..Ret::default()
            }
        });
        let buffer = e.mem.alloc(16);
        install_grow(e, &log, buffer, 4+case.word(0));
args![].to_vec()
}).run().assert_same();
    }

    #[test]
    fn releasing_the_singletons_walks_the_nodes_from_the_last_and_clears_the_slots() {
        Diff::new(entry!(0x00cb_bbd0, hkbasesystem_group::releasing_the_singletons_walks_the_nodes_from_the_last_and_clears_the_slots())).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        let log = Rc::new(RefCell::new(Vec::new()));
        install_router(e, &log, vec![]);
        double(e, &log, REMOVE_REFERENCE_UNCHECKED, 0);
        let slots = e.mem.alloc(0x10);
        e.mem.set_u32(slots, 0x1001);
        e.mem.set_u32(slots + 8, 0x1003);
        let a = node(e, 0, slots);
        let b = node(e, 0, slots + 4);
        let c = node(e, 0, slots + 8);
        link(e, &[a, b, c][..3-case.word(0) as usize]);


        let _frame = e.next_stack_local(0x210);
args![].to_vec()
}).run().assert_same();
    }

    #[test]
    fn shutdown_does_nothing_unless_started() {
        Diff::new(
            entry!(0x00cb_bcb0, hkbasesystem_group::shutdown_does_nothing_unless_started() -> u32),
        )
        .allow_nan_payloads()
        .max_calls(2000)
        .float_sweep(24)
        .setup(|e, _| {
            e.map(0x0100_0000, 0x0030_0000);
            let log = Rc::new(RefCell::new(Vec::new()));
            install_router(e, &log, vec![]);
            args![].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_native_file_system_list_directory() {
        Diff::new(entry!(0x00cb_bd20, hkbasesystem_group::hk_native_file_system_list_directory(u32, u32, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        let log = Rc::new(RefCell::new(Vec::new()));
        e.mem.set_u32(LIST_DIRECTORY_POINTER, 0x0900_0d01);
        double(e, &log, 0x0900_0d01, 0x55);
args![VCALL_THIS, 0x10u32, 0x20u32+case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn string_buffer_construction_points_at_its_own_storage_and_holds_one_zero_byte() {
        Diff::new(entry!(0x00cb_bd80, hkbasesystem_group::string_buffer_construction_points_at_its_own_storage_and_holds_one_zero_byte(u32) -> u32)).goes_by_address(&[0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        let log = Rc::new(RefCell::new(Vec::new()));
        install_router(e, &log, vec![]);
        let buffer = e.mem.alloc(0x8c);
        e.mem.set_u8(buffer + 0xc, 0x41+case.word(0) as u8);
args![buffer].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_native_file_system_open_reader() {
        Diff::new(entry!(0x00cb_bde0, hkbasesystem_group::hk_native_file_system_open_reader(u32, u32) -> u32)).goes_by_address(&[0x00cb_bd80,0x00c8_5750,0x00d2_bd60,0x00d2_bc30]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        let log = Rc::new(RefCell::new(Vec::new()));
        let small_block = e.mem.alloc(0x20);
        let wrapper_block = e.mem.alloc(0x30);
        let (_router, _heap, _small) =
            install_router(e, &log, vec![small_block, wrapper_block]);
        let _reader = install_stream(e, &log, STDIO_READER_CONSTRUCT, 0);
        double(e, &log, BUFFERED_READER_CONSTRUCT, 0x9999);

        let _frame = e.next_stack_local(0x94);
args![VCALL_THIS, 0xabcdu32+case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_native_file_system_open_writer() {
        Diff::new(entry!(0x00cb_bee0, hkbasesystem_group::hk_native_file_system_open_writer(u32, u32) -> u32)).goes_by_address(&[0x00cb_bd80,0x00c8_5750,0x00d2_bf70,0x00d2_7460]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0100_0000, 0x0030_0000);
        let log = Rc::new(RefCell::new(Vec::new()));
        let first = e.mem.alloc(0x20);
        let second = e.mem.alloc(0x30);
        let (_router, _heap, _small) = install_router(e, &log, vec![first, second]);
        let _writer = install_stream(e, &log, STDIO_WRITER_CONSTRUCT, 0);
        double(e, &log, BUFFERED_WRITER_CONSTRUCT, 0x8888);

        let _frame = e.next_stack_local(0x94);
args![VCALL_THIS, 0xabcdu32+case.word(0)].to_vec()
}).run().assert_same();
    }
}
mod hkbinarypackfilewriter_group {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::binary_serialization::hkbinarypackfilewriter_group;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CRT_MEM_SET: u32 = 0x00ec_61c0;

    const MEM_COPY: u32 = 0x00cb_1260;

    const MEM_SET: u32 = 0x00cb_1280;

    const STRING_COPY_N: u32 = 0x00cb_10b0;

    const STRING_LENGTH: u32 = 0x00cb_10d0;

    fn crt_doubles(e: &mut Engine) {
        for address in [MEM_SET, CRT_MEM_SET] {
            e.register_double(address, |e, a| {
                for i in 0..a[2] {
                    e.mem.set_u8(a[0] + i, a[1] as u8);
                }
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
        }
        e.register_double(MEM_COPY, |e, a| {
            for i in 0..a[2] {
                let byte = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, byte);
            }
            Ret::default()
        });
        e.register_double(STRING_COPY_N, |e, a| {
            let text = e.mem.cstr(a[1]);
            for i in 0..a[2] {
                let byte = text.get(i as usize).copied().unwrap_or(0);
                e.mem.set_u8(a[0] + i, byte);
            }
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });
    }

    fn nothing(e: &mut Engine, addresses: &[u32]) {
        for address in addresses {
            e.register_double(*address, |_, _| Ret::default());
        }
    }

    type Writes = Rc<RefCell<Vec<Vec<u8>>>>;

    fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }

    const RELOCATION_INFO_DESTRUCT: u32 = 0x00e0_28e0;

    const VERSION_TEXT: u32 = 0x00db_da20;

    const SLOT_WRITE_OBJECT: u32 = 0x0900_0030;

    #[test]
    fn save_file_header() {
        Diff::new(entry!(
            0x00db_c860,
            hkbinarypackfilewriter_group::save_file_header(u32, u32, u32, u32)
        ))
        .goes_by_address(&[0x00cb_1280, 0x00cb_1260, 0x00db_da20, 0x00e0_28e0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let version = [0u32, 1][0];

            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            crt_doubles(e);
            let seen: Writes = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&seen);
            let writer = object_with_slots(e, &[(0xc, SLOT_WRITE_OBJECT)]);
            e.register_double(SLOT_WRITE_OBJECT, move |e, a| {
                log.borrow_mut().push(e.mem.bytes(a[2], 0x40));
                log.borrow_mut().push(e.mem.bytes(a[4], 0x34));
                Ret::default()
            });
            nothing(e, &[RELOCATION_INFO_DESTRUCT]);
            e.register_double(VERSION_TEXT, |e, a| {
                e.mem.set_cstr(a[0], b"default");
                Ret::default()
            });
            let options = e.mem.alloc(0x20);
            e.mem.set_u32(options, 0x1234_5678);
            e.mem.write(options + 4, &[4, 1, 0, 1]);
            let text = e.mem.alloc(32);
            e.mem.set_cstr(text, b"abcdefghijklmnopqrst");
            e.mem
                .set_u32(options + 0xc, if version == 0 { 0 } else { text });
            args![options, writer, 0x7777u32 + case.word(0), 5u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkbinarypackfilewriter_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::binary_serialization::hkbinarypackfilewriter_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const CAPACITY_MASK: u32 = 0x3fff_ffff;

    const CRT_MEM_SET: u32 = 0x00ec_61c0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_COPY: u32 = 0x00cb_1260;

    const MEM_SET: u32 = 0x00cb_1280;

    const NOT_OWNED: u32 = 0x8000_0000;

    const STRING_COPY_N: u32 = 0x00cb_10b0;

    const STRING_LENGTH: u32 = 0x00cb_10d0;

    fn crt_doubles(e: &mut Engine) {
        for address in [MEM_SET, CRT_MEM_SET] {
            e.register_double(address, |e, a| {
                for i in 0..a[2] {
                    e.mem.set_u8(a[0] + i, a[1] as u8);
                }
                Ret {
                    eax: a[0],
                    ..Ret::default()
                }
            });
        }
        e.register_double(MEM_COPY, |e, a| {
            for i in 0..a[2] {
                let byte = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, byte);
            }
            Ret::default()
        });
        e.register_double(STRING_COPY_N, |e, a| {
            let text = e.mem.cstr(a[1]);
            for i in 0..a[2] {
                let byte = text.get(i as usize).copied().unwrap_or(0);
                e.mem.set_u8(a[0] + i, byte);
            }
            Ret::default()
        });
        e.register_double(STRING_LENGTH, |e, a| Ret {
            eax: e.mem.cstr(a[0]).len() as u32,
            ..Ret::default()
        });
    }

    fn reserve_doubles(e: &mut Engine) {
        fn grow(e: &mut Engine, array: u32, capacity: u32, element: u32) {
            let block = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            let used = e.mem.u32(array + 4) * element;
            for i in 0..used {
                let byte = e.mem.u8(old + i);
                e.mem.set_u8(block + i, byte);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, capacity);
        }
        e.register_double(ARRAY_RESERVE, |e, a| {
            grow(e, a[1], a[2], a[3]);
            Ret::default()
        });
        e.register_double(ARRAY_RESERVE_MORE, |e, a| {
            let capacity = (e.mem.u32(a[1] + 8) & CAPACITY_MASK) + 4;
            grow(e, a[1], capacity, a[2]);
            Ret::default()
        });
    }

    fn router(e: &mut Engine) -> u32 {
        let allocator = object_with_slots(e, &[(0x10, ALLOCATOR_FREE)]);
        let block = e.mem.alloc(0x20);
        e.mem.set_u32(block + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: block,
            ..Ret::default()
        });
        nothing(e, &[ALLOCATOR_FREE]);
        allocator
    }

    fn set_array(e: &mut Engine, array: u32, data: u32, size: u32, capacity: u32) {
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, size);
        e.mem.set_u32(array + 8, capacity);
    }

    fn words(e: &mut Engine, words: &[u32]) -> u32 {
        let block = e.mem.alloc(words.len() as u32 * 4 + 4);
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u32(block + i as u32 * 4, *word);
        }
        block
    }

    const ALLOCATOR_FREE: u32 = 0x0900_0110;

    fn nothing(e: &mut Engine, addresses: &[u32]) {
        for address in addresses {
            e.register_double(*address, |_, _| Ret::default());
        }
    }

    fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }

    const ARCHIVE_CONSTRUCT: u32 = 0x00d6_0830;

    const ARCHIVE_DESTRUCT: u32 = 0x00d6_0590;

    const ARCHIVE_WRITE_32: u32 = 0x00d6_0940;

    const ARCHIVE_WRITE_ARRAY_32: u32 = 0x00d6_0aa0;

    const CLASS_GET_NAME: u32 = 0x00d4_6d40;

    const HOST_ENDIAN_FLAG: u32 = 0x011b_7b89;

    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;

    const PLATFORM_WRITER_GET_LAYOUT: u32 = 0x00e0_2a70;

    const RELOCATION_INFO_DESTRUCT: u32 = 0x00e0_28e0;

    const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;

    type Dumps = Rc<RefCell<Vec<Vec<u32>>>>;

    const SLOT_WRITE_OBJECT: u32 = 0x0900_0030;

    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }

    fn stream(e: &mut Engine, position: u32) -> u32 {
        nothing(
            e,
            &[
                SLOT_IS_OK,
                SLOT_WRITE,
                SLOT_FLUSH,
                SLOT_SUPPORTED,
                SLOT_SEEK,
            ],
        );
        answer(e, SLOT_TELL, position);
        object_with_slots(
            e,
            &[
                (0xc, SLOT_IS_OK),
                (0x10, SLOT_WRITE),
                (0x14, SLOT_FLUSH),
                (0x18, SLOT_SUPPORTED),
                (0x1c, SLOT_SEEK),
                (0x20, SLOT_TELL),
            ],
        )
    }

    const SLOT_FLUSH: u32 = 0x0900_0014;

    const SLOT_IS_OK: u32 = 0x0900_000c;

    const SLOT_SEEK: u32 = 0x0900_001c;

    const SLOT_SUPPORTED: u32 = 0x0900_0018;

    const SLOT_TELL: u32 = 0x0900_0020;

    const SLOT_WRITE: u32 = 0x0900_0010;

    fn record_writes(e: &mut Engine) -> Writes {
        let writes: Writes = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&writes);
        e.register_double(SLOT_WRITE, move |e, a| {
            log.borrow_mut().push(e.mem.bytes(a[1], a[2]));
            Ret {
                eax: a[2],
                ..Ret::default()
            }
        });
        writes
    }

    type Writes = Rc<RefCell<Vec<Vec<u8>>>>;

    const ARCHIVE_WRITE_ARRAY: u32 = 0x00d6_0600;

    const ARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;

    const ARRAY_SWAP: u32 = 0x00d9_ec10;

    const CLASS_GET_SIGNATURE: u32 = 0x00d4_7690;

    const SECTION_INDEX: u32 = 0x00db_dd40;

    const STRING_MAP_CONSTRUCT: u32 = 0x00d8_7790;

    const STRING_MAP_DESTRUCT: u32 = 0x00d8_77d0;

    const STRING_MAP_FIND_KEY: u32 = 0x00d8_7580;

    const STRING_MAP_INSERT: u32 = 0x00d8_74d0;

    const STRING_MAP_IS_VALID: u32 = 0x00d8_74b0;

    fn objects_fixture(e: &mut Engine, option_byte: u8, types_index: u32) -> (u32, u32, u32) {
        object_doubles(e);
        info_writer(e);
        answer(e, SECTION_INDEX, types_index);

        let stream = stream(e, 0);
        let tick = Rc::new(RefCell::new(0x100u32));
        e.register_double(SLOT_TELL, move |_, _| {
            let now = *tick.borrow();
            *tick.borrow_mut() += 0x10;
            Ret {
                eax: now,
                ..Ret::default()
            }
        });
        e.mem.write(0x0111_1000, &[1, 2, 3, 4]);
        let pending = words(
            e,
            &[
                0x0111_0000,
                0x0110_0000,
                0,
                0,
                1,
                8,
                0x0111_1000,
                0,
                0,
                0,
                1,
                4,
                0x0111_2000,
                0x0110_0000,
                0,
                0,
                0,
                2,
            ],
        );
        let exports = words(e, &[0xffff_ffff, 0, 0xe1, 0x0113_0000]);
        let this = e.mem.alloc(0x100);
        e.mem.set_u32(this + 8, pending);
        e.mem.set_u32(this + 0xc, 3);
        e.mem.set_u32(this + 0x2c, exports);
        e.mem.set_u32(this + 0x34, 1);
        let options = e.mem.alloc(0x10);
        e.mem.set_u8(options + 8, option_byte);
        let sections = e.mem.alloc(0x60);
        let context = e.mem.alloc(0x50);
        e.mem.set_u32(context, options);
        e.mem.set_u32(context + 4, sections);
        e.mem.set_u32(context + 8, 2);
        e.mem.set_u32(context + 0x1c, stream);
        set_array(e, context + 0x10, 0, 0, NOT_OWNED);
        set_array(e, context + 0x40, 0, 0, NOT_OWNED);
        let writer = object_with_slots(e, &[(0xc, SLOT_WRITE_OBJECT)]);
        let writer_vtable = e.mem.u32(writer);
        e.mem.set_u32(context + 0x20, writer_vtable);
        (this, context, stream)
    }

    fn info_writer(e: &mut Engine) {
        e.register_double(SLOT_WRITE_OBJECT, |e, a| {
            let info = a[4];
            let relocations = words(e, &[0x1010, 0x1020]);
            set_array(e, info, relocations, 1, 1);
            let imports = words(e, &[0x2000, 0xa1, 0, 0, 0x2010, 0xa2, 0, 0]);
            set_array(e, info + 0xc, imports, 2, 2);
            Ret::default()
        });
    }

    fn object_doubles(e: &mut Engine) {
        crt_doubles(e);
        reserve_doubles(e);
        router(e);
        answer(e, STRING_LENGTH, 3);
        answer(e, CLASS_GET_SIGNATURE, 0);
        e.register_double(CLASS_GET_NAME, |_, a| Ret {
            eax: if a[0] == 0 { 0x0112_0000 } else { a[0] },
            ..Ret::default()
        });
        let seen = Rc::new(RefCell::new(Vec::<u32>::new()));
        let log = Rc::clone(&seen);
        e.register_double(STRING_MAP_INSERT, move |_, a| {
            log.borrow_mut().push(a[1]);
            Ret::default()
        });
        e.register_double(STRING_MAP_FIND_KEY, |_, a| Ret {
            eax: a[1],
            ..Ret::default()
        });
        e.register_double(STRING_MAP_IS_VALID, move |e, a| {
            e.mem.set_u8(a[1], u8::from(seen.borrow().contains(&a[2])));
            Ret::default()
        });
        nothing(
            e,
            &[
                STRING_MAP_CONSTRUCT,
                STRING_MAP_DESTRUCT,
                ARCHIVE_CONSTRUCT,
                ARCHIVE_WRITE_32,
                ARCHIVE_WRITE_RAW,
                ARCHIVE_WRITE_ARRAY,
                ARCHIVE_DESTRUCT,
                RELOCATION_INFO_DESTRUCT,
            ],
        );
        e.register_double(ARRAY_SWAP, |e, a| {
            for i in 0..3 {
                let mine = e.mem.u32(a[0] + i * 4);
                let other = e.mem.u32(a[1] + i * 4);
                e.mem.set_u32(a[0] + i * 4, other);
                e.mem.set_u32(a[1] + i * 4, mine);
            }
            Ret::default()
        });
        e.register_double(MAP_GET_WITH_DEFAULT, |_, a| Ret {
            eax: match a[1] {
                0xa1 => 0x77,
                0xe1 => 1,
                _ => a[2],
            },
            ..Ret::default()
        });
    }

    const PLATFORM_WRITER_CONSTRUCT: u32 = 0x00e0_2bb0;

    const PLATFORM_WRITER_DESTRUCT: u32 = 0x00e0_2c70;

    const SUB_STREAM_VTABLE: u32 = 0x010d_65ec;

    const VERSION_TEXT: u32 = 0x00db_da20;

    #[test]
    fn fill_section_tags() {
        Diff::new(entry!(
            0x00db_c7a0,
            hkbinarypackfilewriter_link::fill_section_tags(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0, 0x00db_d720])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            crt_doubles(e);
            reserve_doubles(e);
            let _allocator = router(e);
            let alpha = e.mem.alloc(8);
            e.mem.set_cstr(
                alpha,
                if case.word(0) == 0 {
                    b"alpha"
                } else {
                    b"gamma"
                },
            );
            let long = e.mem.alloc(32);
            e.mem.set_cstr(long, b"a-name-longer-than-nineteen");
            let names = words(e, &[alpha, long]);
            let this = e.mem.alloc(0x80);
            e.mem.set_u32(this + 0x64, names);
            e.mem.set_u32(this + 0x68, 2);
            let context = e.mem.alloc(0x50);
            set_array(e, context + 4, 0, 0, NOT_OWNED);
            args![this, context].to_vec()
        })
        .goes_by_address(&[0x00cb_1280, 0x00cb_10b0])
        .run()
        .assert_same();
    }

    #[test]
    fn do_deferred_writes() {
        Diff::new(entry!(
            0x00db_c960,
            hkbinarypackfilewriter_link::do_deferred_writes(Ptr, u32, u32)
        ))
        .goes_by_address(&[
            0x00d6_0830,
            0x00c8_5750,
            0x00c9_08c0,
            0x00d8_7800,
            0x00e0_28e0,
            0x00d4_6d40,
            0x00d6_0590,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            reserve_doubles(e);
            let _allocator = router(e);
            let stream = stream(e, 0x40);
            let dumps: Dumps = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&dumps);
            e.register_double(ARCHIVE_WRITE_ARRAY_32, move |e, a| {
                log.borrow_mut()
                    .push((0..a[2]).map(|i| e.mem.u32(a[1] + i * 4)).collect());
                Ret::default()
            });
            nothing(
                e,
                &[
                    ARCHIVE_CONSTRUCT,
                    ARCHIVE_WRITE_32,
                    ARCHIVE_DESTRUCT,
                    RELOCATION_INFO_DESTRUCT,
                    SLOT_WRITE_OBJECT,
                ],
            );
            e.register_double(MAP_GET_WITH_DEFAULT, |_, a| Ret {
                eax: match a[1] {
                    0xa1 => 0,
                    0xa2 => 5,
                    _ => a[2],
                },
                ..Ret::default()
            });
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, |_, a| Ret {
                eax: match a[1] {
                    0xb1 => 11,
                    0xb2 => 12,
                    0x7000 => 21,
                    _ => a[2],
                },
                ..Ret::default()
            });
            answer(e, CLASS_GET_NAME, 0x7000);
            let layout = words(e, &[0x0000_0100]);
            answer(e, PLATFORM_WRITER_GET_LAYOUT, layout);
            e.mem.set_u8(HOST_ENDIAN_FLAG, 0);
            let pending = words(e, &[0x6100, 0, 0, 0, 0, 0]);
            let this = e.mem.alloc(0x100);
            e.mem.set_u32(this + 8, pending);
            e.mem.set_u32(this + 0x8c, 1);
            e.mem.set_u32(this + 0x90, 0);
            let section = e.mem.alloc(0x30);
            e.mem.set_u32(section + 0x14, 0x1000);
            e.mem.set_u32(section + 0x1c, 0x20);
            e.mem.set_u32(section + 0x20, 0x40);
            let entries = e.mem.alloc(0x40);
            e.mem.set_u32(entries, 0x500);
            e.mem.set_u32(entries + 4, 0x600);
            e.mem.set_u32(entries + 8, 0x700);
            e.mem.set_u32(entries + 12, 0x800);
            e.mem.set_u32(entries + 40, 0xffff_ffff);
            e.mem.set_u32(entries + 44, 7);
            let first = words(
                e,
                &[0x1030, 0xa1, 0, 0, 0x1040, 0xa2, 0, 0, 0x1050, 0xa3, 0, 0],
            );
            let second = words(e, &[0x1050, 0xb1, 0x1060, 0xb2]);
            let info = e.mem.alloc(0x34);
            set_array(e, info + 0xc, first, 3, 3);
            set_array(e, info + 0x18, second, 2, 2);
            let context = e.mem.alloc(0x50);
            e.mem.set_u32(context + 4, section);
            e.mem.set_u32(context + 8, 1);
            e.mem.set_u32(context + 0x10, entries);
            e.mem.set_u32(context + 0x1c, stream);
            e.mem.set_u32(context + 0x40, info);
            e.mem.set_u32(context + 0x44, 1);
            let writer = object_with_slots(e, &[(0xc, SLOT_WRITE_OBJECT)]);
            let writer_vtable = e.mem.u32(writer);
            e.mem.set_u32(context + 0x20, writer_vtable);
            args![this, context, 0x77u32 + case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00d6_0aa0, 0x00e0_2a70, 0x00d6_0940])
        .run()
        .assert_same();
    }

    #[test]
    fn pad_up() {
        Diff::new(entry!(
            0x00db_cdd0,
            hkbinarypackfilewriter_link::pad_up(u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            crt_doubles(e);
            reserve_doubles(e);
            let _allocator = router(e);
            let stream = stream(e, 5);
            let _writes = record_writes(e);

            args![16u32 + case.word(0), stream].to_vec()
        })
        .goes_by_address(&[0x00ec_61c0])
        .run()
        .assert_same();
    }

    #[test]
    fn write_all_objects() {
        Diff::new(entry!(
            0x00db_cea0,
            hkbinarypackfilewriter_link::write_all_objects(Ptr, u32)
        ))
        .goes_by_address(&[
            0x00d4_6d40,
            0x00d8_74b0,
            0x00db_cdd0,
            0x00d8_77d0,
            0x00c8_5750,
            0x00c9_08c0,
            0x00c9_0940,
            0x00d6_0830,
            0x00d6_0600,
            0x00d9_ec10,
            0x00cb_10d0,
            0x00d6_07b0,
            0x00d6_0590,
            0x00e0_28e0,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (this, context, _stream) = objects_fixture(e, 1, 7 + case.word(0));
            let _writes = record_writes(e);
            let dumps: Dumps = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&dumps);
            e.register_double(ARCHIVE_WRITE_ARRAY, move |e, a| {
                log.borrow_mut()
                    .push((0..a[3]).map(|i| e.mem.u32(a[1] + i * 4)).collect());
                Ret::default()
            });
            args![this, context].to_vec()
        })
        .goes_by_address(&[0x00d8_7790, 0x00d8_74d0, 0x00db_c6f0, 0x00d8_7580, 0x00db_dd40, 0x00d6_0940])
        .run()
        .assert_same();
    }

    #[test]
    fn save() {
        Diff::new(entry!(0x00db_d620, hkbinarypackfilewriter_link::save(Ptr, u32, u32) -> u32))
            .goes_by_address(&[
                0x00db_d8a0,
                0x00db_c7a0,
                0x00db_d720,
                0x00db_cea0,
                0x00db_c960,
                0x00db_d910,
            ])
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                object_doubles(e);

                let inner = stream(e, 0x40 + case.word(0));
                answer(e, SLOT_TELL, 0x40);
                let slots = [
                    (0xc, 0x00db_d730),
                    (0x10, 0x00db_d750),
                    (0x14, 0x00db_d760),
                    (0x18, 0x00db_d770),
                    (0x1c, 0x00db_d790),
                    (0x20, 0x00db_d7d0),
                ];
                for (offset, target) in slots {
                    e.mem.set_u32(SUB_STREAM_VTABLE + offset, target);
                }
                let writer = object_with_slots(e, &[(0xc, SLOT_WRITE_OBJECT)]);
                let writer_vtable = e.mem.u32(writer);
                e.register_double(PLATFORM_WRITER_CONSTRUCT, move |e, a| {
                    e.mem.set_u32(a[0], writer_vtable);
                    Ret::default()
                });
                nothing(
                    e,
                    &[
                        SLOT_WRITE_OBJECT,
                        VERSION_TEXT,
                        PLATFORM_WRITER_DESTRUCT,
                        ARCHIVE_WRITE_ARRAY_32,
                    ],
                );
                answer(e, STRING_MAP_GET_WITH_DEFAULT, 0);
                answer(e, SECTION_INDEX, 0);
                let layout = words(e, &[0]);
                answer(e, PLATFORM_WRITER_GET_LAYOUT, layout);
                let name = e.mem.alloc(8);
                e.mem.set_cstr(name, b"__data__");
                let names = words(e, &[name]);
                let pending = e.mem.alloc(0x20);
                e.mem.set_u32(pending, 0x0111_0000);
                let this = e.mem.alloc(0x100);
                e.mem.set_u32(this + 8, pending);
                e.mem.set_u32(this + 0xc, 1);
                e.mem.set_u32(this + 0x64, names);
                e.mem.set_u32(this + 0x68, 1);
                let options = e.mem.alloc(0x20);
                args![this, inner, options].to_vec()
            })
            .goes_by_address(&[0x00db_c860])
            .run()
            .assert_same();
    }

    #[test]
    fn add_local() {
        Diff::new(entry!(
            0x00db_d820,
            hkbinarypackfilewriter_link::add_local(Ptr, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            reserve_doubles(e);
            let _allocator = router(e);
            let data = e.mem.alloc(32);
            let array = e.mem.alloc(16);
            set_array(e, array, data, 1, 4);
            args![array, 0xaau32 + case.word(0), 0xbbu32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkbinarytagfilereader_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::binary_serialization::hkbinarytagfilereader_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    #[derive(Default)]
    struct Stream(Vec<u8>);
    impl Stream {
        /// A variable-length integer: the sign in bit 0 and six value bits in bits 1 to 6 of
        /// the first byte, seven more value bits in each following byte, bit 7 of a byte
        /// saying that another byte follows.
        fn int(mut self, value: i64) -> Self {
            let mut magnitude = value.unsigned_abs();
            let mut bytes = vec![(((magnitude & 0x3f) << 1) as u8) | u8::from(value < 0)];
            magnitude >>= 6;
            while magnitude != 0 {
                let last = bytes.len() - 1;
                bytes[last] |= 0x80;
                bytes.push((magnitude & 0x7f) as u8);
                magnitude >>= 7;
            }
            self.0.extend(bytes);
            self
        }

        fn byte(mut self, value: u8) -> Self {
            self.0.push(value);
            self
        }

        fn text(mut self, value: &str) -> Self {
            self.0.extend(value.bytes());
            self
        }
    }

    const ARCHIVE_CONSTRUCT: u32 = 0x00dd_9130;

    const ARCHIVE_DESTRUCT: u32 = 0x00dd_91f0;

    const ARRAY_ELEMENT: u32 = 0x00db_ab90;

    const ARRAY_GET_CLASS: u32 = 0x00db_ac20;

    const ARRAY_GET_TYPE: u32 = 0x00db_ac10;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const ARRAY_SET_BYTES: u32 = 0x00db_ae10;

    const ARRAY_SET_FLOATS: u32 = 0x00db_ae80;

    const ARRAY_SET_SIZE: u32 = 0x00db_abe0;

    const ARRAY_SWIZZLE_MEMBER: u32 = 0x00db_aea0;

    const CAPACITY_MASK: u32 = 0x3fff_ffff;

    const DATA_CLASS_ALL_MEMBER_INFO: u32 = 0x00db_aed0;

    const DATA_CLASS_CONSTRUCT: u32 = 0x00db_a650;

    const DATA_CLASS_DESTRUCT: u32 = 0x00db_a660;

    const DATA_CLASS_NUM_MEMBERS: u32 = 0x00db_a730;

    const DATA_OBJECT_CONSTRUCT: u32 = 0x00db_a760;

    const DATA_OBJECT_COPY: u32 = 0x00db_a780;

    const DATA_OBJECT_DESTRUCT: u32 = 0x00db_a7f0;

    const DATA_OBJECT_INDEX: u32 = 0x00db_a870;

    const EASY_ALLOC: u32 = 0x00c8_5690;

    const EASY_FREE: u32 = 0x00c8_56c0;

    const ELEMENT_AS_ARRAY: u32 = 0x00db_acd0;

    const ELEMENT_SET_INT: u32 = 0x00db_ada0;

    const ELEMENT_SET_OBJECT: u32 = 0x00db_ad00;

    const ELEMENT_SET_STRING: u32 = 0x00db_adc0;

    const ELEMENT_SET_VECTOR: u32 = 0x00db_ad60;

    const ERROR_BUILDER_APPEND: u32 = 0x00cc_01c0;

    const ERROR_BUILDER_CONSTRUCT: u32 = 0x00cb_1600;

    const ERROR_BUILDER_DESTRUCT: u32 = 0x00cc_00e0;

    const ERROR_SINK: u32 = 0x0126_8360;

    const HANDLE_RELEASE: u32 = 0x00db_ab70;

    const HANDLE_SET: u32 = 0x00db_ab50;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const READ_ARRAY: u32 = 0x00dd_8fe0;

    const READ_RAW: u32 = 0x00dd_90d0;

    const VALUE_GET_TYPE: u32 = 0x00db_a920;

    const VALUE_SET_BYTE: u32 = 0x00db_aa30;

    const VALUE_SET_FLOAT: u32 = 0x00db_aab0;

    const VALUE_SET_INT_64: u32 = 0x00db_aa90;

    const VALUE_SET_OBJECT: u32 = 0x00db_aa50;

    const VALUE_SET_STRING: u32 = 0x00db_ab30;

    const VALUE_SET_VECTOR: u32 = 0x00db_ab10;

    fn externals(e: &mut Engine) {
        let heap = object_with_slots(e, &[(0x10, HEAP_FREE)]);
        let temporary = object_with_slots(e, &[(0xc, TEMP_ALLOC), (0x10, TEMP_FREE)]);
        let pool = e.mem.alloc(0x4000);
        let block = e.mem.alloc(0x20);
        e.mem.set_u32(block, pool);
        e.mem.set_u32(block + 0xc, temporary);
        e.mem.set_u32(block + 0x10, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: block,
            ..Ret::default()
        });
        e.register_double(TEMP_ALLOC, |e, a| {
            let size = e.mem.u32(a[1]);
            Ret {
                eax: e.mem.alloc(size.max(4)),
                ..Ret::default()
            }
        });
        e.register_double(EASY_ALLOC, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        fn grow(e: &mut Engine, array: u32, capacity: u32, element: u32) {
            let block = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for i in 0..e.mem.u32(array + 4) * element {
                let byte = e.mem.u8(old + i);
                e.mem.set_u8(block + i, byte);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, capacity);
        }
        e.register_double(ARRAY_RESERVE, |e, a| {
            grow(e, a[1], a[2], a[3]);
            Ret::default()
        });
        e.register_double(ARRAY_RESERVE_MORE, |e, a| {
            let capacity = (e.mem.u32(a[1] + 8) & CAPACITY_MASK) + 4;
            grow(e, a[1], capacity, a[2]);
            Ret::default()
        });
        for address in [ARRAY_ELEMENT, DATA_OBJECT_INDEX, ARRAY_SWIZZLE_MEMBER] {
            e.register_double(address, |_, a| Ret {
                eax: a[1],
                ..Ret::default()
            });
        }
        let go_on = e.mem.alloc(4);
        e.mem.set_u32(go_on, 1);
        answer(e, CHECK_STATUS, go_on);
        answer(e, BUILD_CLASS, 0x0c1a_5500);
        answer(e, CREATE_OBJECT, 0x0b0b_0001);
        answer(e, MAKE_ARRAY, 0x0a0a_0001);
        let sink = object_with_slots(e, &[(0xc, SINK)]);
        e.mem.set_u32(ERROR_SINK, sink);
        nothing(
            e,
            &[
                TEMP_FREE,
                HEAP_FREE,
                ADD_MEMBER,
                SINK,
                EASY_FREE,
                ARCHIVE_CONSTRUCT,
                ARCHIVE_DESTRUCT,
                DATA_CLASS_CONSTRUCT,
                DATA_CLASS_DESTRUCT,
                DATA_CLASS_NUM_MEMBERS,
                DATA_CLASS_ALL_MEMBER_INFO,
                DATA_OBJECT_CONSTRUCT,
                DATA_OBJECT_COPY,
                DATA_OBJECT_DESTRUCT,
                VALUE_GET_TYPE,
                VALUE_SET_BYTE,
                VALUE_SET_INT_64,
                VALUE_SET_FLOAT,
                VALUE_SET_VECTOR,
                VALUE_SET_OBJECT,
                VALUE_SET_STRING,
                HANDLE_SET,
                HANDLE_RELEASE,
                ARRAY_GET_TYPE,
                ARRAY_SET_SIZE,
                ARRAY_GET_CLASS,
                ARRAY_SET_BYTES,
                ARRAY_SET_FLOATS,
                ELEMENT_SET_INT,
                ELEMENT_SET_VECTOR,
                ELEMENT_SET_OBJECT,
                ELEMENT_SET_STRING,
                ELEMENT_AS_ARRAY,
                ERROR_BUILDER_CONSTRUCT,
                ERROR_BUILDER_APPEND,
                ERROR_BUILDER_DESTRUCT,
            ],
        );
    }

    fn feed(e: &mut Engine, stream: Stream) -> Input {
        let input: Input = Rc::new(RefCell::new(stream.0.into_iter().collect()));
        let reads = Rc::clone(&input);
        e.register_double(READ_ARRAY, move |e, a| {
            for i in 0..a[2].wrapping_mul(a[3]) {
                let byte = reads.borrow_mut().pop_front().expect("the input is empty");
                e.mem.set_u8(a[1] + i, byte);
            }
            Ret::default()
        });
        let raw = Rc::clone(&input);
        e.register_double(READ_RAW, move |e, a| {
            for i in 0..a[2] {
                let byte = raw.borrow_mut().pop_front().expect("the input is empty");
                e.mem.set_u8(a[1] + i, byte);
            }
            Ret::default()
        });
        input
    }

    const ADD_MEMBER: u32 = 0x0900_0224;

    const BUILD_CLASS: u32 = 0x0900_020c;

    const CHECK_STATUS: u32 = 0x0900_0218;

    const CREATE_OBJECT: u32 = 0x0900_0210;

    const HEAP_FREE: u32 = 0x0900_0110;

    type Input = Rc<RefCell<std::collections::VecDeque<u8>>>;

    const MAKE_ARRAY: u32 = 0x0900_0214;

    const SINK: u32 = 0x0900_030c;

    const TEMP_ALLOC: u32 = 0x0900_000c;

    const TEMP_FREE: u32 = 0x0900_0010;

    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }

    fn nothing(e: &mut Engine, addresses: &[u32]) {
        for address in addresses {
            e.register_double(*address, |_, _| Ret::default());
        }
    }

    fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }

    const NOT_OWNED: u32 = 0x8000_0000;

    fn reader(e: &mut Engine) -> (u32, u32) {
        let builder = object_with_slots(
            e,
            &[
                (0xc, BUILD_CLASS),
                (0x10, CREATE_OBJECT),
                (0x14, MAKE_ARRAY),
                (0x18, CHECK_STATUS),
                (0x24, ADD_MEMBER),
            ],
        );
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x10, builder);
        for array in [0x18u32, 0x24, 0x30] {
            set_array(e, this + array, 0, 0, NOT_OWNED);
        }
        (this, builder)
    }

    fn set_array(e: &mut Engine, array: u32, data: u32, size: u32, capacity: u32) {
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, size);
        e.mem.set_u32(array + 8, capacity);
    }

    fn words(e: &mut Engine, words: &[u32]) -> u32 {
        let block = e.mem.alloc(words.len() as u32 * 4 + 4);
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u32(block + i as u32 * 4, *word);
        }
        block
    }

    const OBJECT_DELETE: u32 = 0x0900_0500;

    fn sequence(e: &mut Engine, address: u32, values: &[u32]) {
        let mut queue: std::collections::VecDeque<u32> = values.iter().copied().collect();
        e.register_double(address, move |_, _| Ret {
            eax: queue.pop_front().expect("the sequence has no more answers"),
            ..Ret::default()
        });
    }

    fn watch(e: &mut Engine, address: u32, arg: usize, count: u32, value: u32) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(address, move |e, a| {
            log.borrow_mut().push(dwords(e, a[arg], count));
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
        seen
    }

    type Seen = Rc<RefCell<Vec<Vec<u32>>>>;

    fn dwords(e: &Engine, address: u32, count: u32) -> Vec<u32> {
        (0..count).map(|i| e.mem.u32(address + i * 4)).collect()
    }

    #[test]
    fn read_bitfield() {
        Diff::new(entry!(
            0x00dc_5e10,
            hkbinarytagfilereader_link::read_bitfield(u32, i32, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0, 0x00dd_8fe0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            externals(e);
            let (this, _) = reader(e);
            let _input = feed(e, Stream::default().byte(0b1011_0001).byte(0b0000_0011));
            let array = e.mem.alloc(0x10);
            set_array(e, array, 0, 0, NOT_OWNED);
            args![this, 10u32 - case.word(0), array].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn reader_construct() {
        Diff::new(
            entry!(0x00dc_5f30, hkbinarytagfilereader_link::reader_construct(u32, u32, u32) -> u32),
        )
        .goes_by_address(&[0x00dd_9130, 0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            externals(e);
            let this = e.mem.alloc(0x40);
            args![this, 0x1234_5600u32 + case.word(0), 0x0b0b_0000u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn reader_destruct() {
        Diff::new(entry!(
            0x00dc_6020,
            hkbinarytagfilereader_link::reader_destruct(u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c8_56c0, 0x00dd_91f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            externals(e);
            let (this, _) = reader(e);
            let object = object_with_slots(e, &[(0, OBJECT_DELETE)]);
            nothing(e, &[OBJECT_DELETE]);
            e.mem.set_u32(this + 0x14, object);
            let strings = words(e, &[0x10, 0x20, 0x30, 0x40]);
            set_array(e, this + 0x24, strings, 4, 6);
            let objects = words(e, &[1, 2]);
            set_array(e, this + 0x30, objects, 2, 2);
            let classes = words(e, &[0, 0, 0]);
            set_array(e, this + 0x18, classes, 3 - case.word(0), 0x8000_0003);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn read_array_items() {
        Diff::new(entry!(
            0x00dc_6100,
            hkbinarytagfilereader_link::read_array_items(u32, u32, i32)
        ))
        .goes_by_address(&[0x00db_ac10, 0x00c8_5750, 0x00dd_8fe0, 0x00db_ae10])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            externals(e);
            let (this, _) = reader(e);
            let array = e.mem.alloc(8);
            sequence(e, ARRAY_GET_TYPE, &[1, 1]);
            let _input = feed(
                e,
                Stream::default()
                    .byte(7)
                    .byte(8)
                    .byte(9 + case.word(0) as u8),
            );
            args![this, array, 3u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn read_binary_value() {
        Diff::new(entry!(
            0x00dc_6720,
            hkbinarytagfilereader_link::read_binary_value(u32, u32, u32, u32)
        ))
        .goes_by_address(&[
            0x00db_a760,
            0x00db_ab50,
            0x00dc_6100,
            0x00db_ab70,
            0x00db_a7f0,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            externals(e);
            let (this, _builder) = reader(e);
            let info = words(e, &[0xaa, 0, 0x22, 0, 4]);
            sequence(e, ARRAY_GET_TYPE, &[2]);
            let _made = watch(e, MAKE_ARRAY, 2, 5, 0x0a0a_0007);
            let _input = feed(e, Stream::default().int(1).int(2).int(3).int(4));
            args![this, 0x1000u32 + case.word(0), 0x2000u32, info].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn read_object() {
        Diff::new(
            entry!(0x00dc_6970, hkbinarytagfilereader_link::read_object(u32, u32, i32) -> u32),
        )
        .goes_by_address(&[0x00db_a760])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            externals(e);
            let (this, builder) = reader(e);
            let classes = words(e, &[0, 0xc1a5]);
            set_array(e, this + 0x18, classes, 2, 2);
            let objects = words(e, &[0x0b0c_0001, 0x0b0c_0002]);
            set_array(e, this + 0x30, objects, 2, 2);
            let _ = builder;
            let _input = feed(e, Stream::default().int(5).int(1).int(0));
            let out = e.mem.alloc(8);
            args![this, out, -1i32 - case.word(0) as i32].to_vec()
        })
        .goes_by_address(&[0x00dc_5bd0, 0x00db_a650, 0x00db_a730, 0x00cb_1600, 0x00cc_01c0, 0x00cc_00e0, 0x00c8_5750, 0x00dc_5e10, 0x00db_aed0, 0x00db_a780, 0x00db_a7f0, 0x00db_a660])
        .run()
        .assert_same();
    }

    #[test]
    fn read_class() {
        Diff::new(entry!(0x00dc_6c90, hkbinarytagfilereader_link::read_class(u32) -> u32))
            .goes_by_address(&[0x00dc_5d90, 0x00c8_5750])
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                externals(e);
                let (this, builder) = reader(e);
                let classes = words(e, &[0, 0xc1a5 + case.word(0)]);
                set_array(e, this + 0x18, classes, 2, 2);
                let objects = words(e, &[0x0b0c_0001, 0x0b0c_0002]);
                set_array(e, this + 0x30, objects, 2, 2);
                let _ = builder;
                let zero = e.mem.alloc(4);
                answer(e, CHECK_STATUS, zero);
                let _input = feed(e, Stream::default().int(1).text("A").int(2));
                args![this].to_vec()
            })
            .goes_by_address(&[0x00dc_5bd0])
            .run()
            .assert_same();
    }
}
mod hkbinarytagfilewriter_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::binary_serialization::hkbinarytagfilewriter_link;
    use engine_typed::havok::binary_serialization::HkMapBase;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn install_router(e: &mut Engine) -> (u32, u32) {
        let mut objects = [0u32; 2];
        for (n, base) in [ALLOCATOR_GROWTH, ALLOCATOR_BLOCKS].into_iter().enumerate() {
            let vtable = e.mem.alloc(0x20);
            for slot in [4u32, 8, 0xc, 0x10] {
                e.mem.set_u32(vtable + slot, base + slot);
            }
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, vtable);
            objects[n] = object;
            e.register(base + 4, |e, a| ret(e.mem.alloc(a[1])));
            e.register(base + 8, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(base + 0xc, |e, a| {
                let size = e.mem.u32(a[1]);
                ret(e.mem.alloc(size))
            });
            e.register(base + 0x10, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
        }
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0xc, objects[0]);
        e.mem.set_u32(router + 0x10, objects[1]);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
        (objects[0], objects[1])
    }

    fn new_map(e: &mut Engine) -> u32 {
        let map = e.mem.alloc(12);
        e.mem.set_i32(map + 8, -1);
        map
    }

    const ALLOCATOR_BLOCKS: u32 = 0x0900_0200;

    const ALLOCATOR_GROWTH: u32 = 0x0900_0100;

    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    #[test]
    fn insert_grows_the_empty_table_and_replaces_equal_keys() {
        Diff::new(entry!(
            0x00db_e810,
            hkbinarytagfilewriter_link::insert_grows_the_empty_table_and_replaces_equal_keys(
                Ptr<HkMapBase>,
                Ptr,
                u32,
                u32,
                u32,
            )
        ))
        .goes_by_address(&[0x00db_ec60])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0101_1000, 0x1000);
            e.map(0x010d_6000, 0x1000);

            let (_, blocks) = install_router(e);
            let map = new_map(e);
            args![map, blocks, 0x100u32, 1u32, 11u32 + case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn resize_moves_every_element_and_frees_the_old_table() {
        Diff::new(entry!(
            0x00db_ec60,
            hkbinarytagfilewriter_link::resize_moves_every_element_and_frees_the_old_table(
                Ptr<HkMapBase>,
                Ptr,
                i32,
            )
        ))
        .goes_by_address(&[0x00db_e810])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0101_1000, 0x1000);
            e.map(0x010d_6000, 0x1000);

            let (_, blocks) = install_router(e);
            let map = new_map(e);
            for high in 1..=3u32 {
                e.call(
                    0x00db_e810,
                    &args![map, blocks, 0x40u32 * high, high, high + 100],
                );
            }
            let _old = e.mem.u32(map);
            args![map, blocks, 16i32 << case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkbsdsocket_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::binary_serialization::hkbsdsocket_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CONNECT: u32 = 0x00ee_6d62;

    const HANDLE: u32 = 0x20;

    const HOST_TO_NET_SHORT: u32 = 0x00ee_6d74;

    const INET_ADDR: u32 = 0x00ee_6d6e;

    const MEM_COPY: u32 = 0x00cb_1260;

    const MEM_SET: u32 = 0x00cb_1280;

    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }

    fn capture(e: &mut Engine, address: u32, index: usize, length: u32, value: u32) -> Seen {
        let seen: Seen = Rc::new(RefCell::new(Vec::new()));
        let sink = Rc::clone(&seen);
        e.register_double(address, move |e, a| {
            *sink.borrow_mut() = e.mem.bytes(a[index], length);
            Ret {
                eax: value,
                ..Ret::default()
            }
        });
        seen
    }

    fn memory_doubles(e: &mut Engine) {
        e.register_double(MEM_SET, |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[0] + i, a[1] as u8);
            }
            Ret::default()
        });
        e.register_double(MEM_COPY, |e, a| {
            for i in 0..a[2] {
                let byte = e.mem.u8(a[1] + i);
                e.mem.set_u8(a[0] + i, byte);
            }
            Ret::default()
        });
        answer(e, HOST_TO_NET_SHORT, 0x5000);
    }

    fn socket_object(e: &mut Engine, handle: u32) -> u32 {
        answer(e, CLOSE_SLOT_DOUBLE, 0);
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable + 0x10, CLOSE_SLOT_DOUBLE);
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        e.mem.set_u32(object + HANDLE, handle);
        object
    }

    const CLOSE_SLOT_DOUBLE: u32 = 0x0900_0010;

    type Seen = Rc<RefCell<Vec<u8>>>;

    const ACCEPT: u32 = 0x00ee_6db0;

    const BASE_CONSTRUCT: u32 = 0x00d2_b850;

    const INET_NTOA: u32 = 0x00ee_6da4;

    const IS_SET: u32 = 0x00ee_6db6;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const NET_TO_HOST_SHORT: u32 = 0x00ee_6daa;

    const REPORT_SINK: u32 = 0x0126_8360;

    const SELECT: u32 = 0x00ee_6dbc;

    const SET_SOCKET_OPTION: u32 = 0x00ee_6d9e;

    const STRING_BUF_ASSIGN: u32 = 0x00d6_1c10;

    const STRING_BUF_CONSTRUCT: u32 = 0x00cb_bd80;

    const STRING_BUF_DESTRUCT: u32 = 0x00cb_bd40;

    const STRING_BUF_FORMAT: u32 = 0x00d6_1d00;

    const TEXT_BUILDER_APPEND: u32 = 0x00cc_01c0;

    const TEXT_BUILDER_APPEND_INT: u32 = 0x00cc_0280;

    const TEXT_BUILDER_APPEND_STRING_BUF: u32 = 0x00cc_05f0;

    const TEXT_BUILDER_CONSTRUCT: u32 = 0x00cb_1600;

    const TEXT_BUILDER_DESTRUCT: u32 = 0x00cc_00e0;

    fn poll_doubles(e: &mut Engine, ready: u32, in_set: u32, accepted: u32) -> u32 {
        text_doubles(e, 0);
        answer(e, SELECT, ready);
        answer(e, IS_SET, in_set);
        answer(e, SET_SOCKET_OPTION, 0);
        e.register_double(ACCEPT, move |e, a| {
            e.mem.write(a[1], &[2, 0, 0x1f, 0x90, 192, 168, 1, 2]);
            Ret {
                eax: accepted,
                ..Ret::default()
            }
        });
        answer(e, NET_TO_HOST_SHORT, 0x1f90);
        answer(e, INET_NTOA, 0x0900_1000);
        answer(e, BASE_CONSTRUCT, 0);
        let block = e.mem.alloc(0x30);
        answer(e, ALLOCATE_SLOT_DOUBLE, block);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 4, ALLOCATE_SLOT_DOUBLE);
        let allocator = e.mem.alloc(8);
        e.mem.set_u32(allocator, vtable);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        answer(e, MEMORY_ROUTER, router);
        block
    }

    const ALLOCATE_SLOT_DOUBLE: u32 = 0x0900_0030;

    fn text_doubles(e: &mut Engine, verdict: u32) {
        answer(e, SINK_SLOT_DOUBLE, verdict);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, SINK_SLOT_DOUBLE);
        let sink = e.mem.alloc(8);
        e.mem.set_u32(sink, vtable);
        e.mem.set_u32(REPORT_SINK, sink);
        for address in [
            TEXT_BUILDER_APPEND,
            TEXT_BUILDER_APPEND_STRING_BUF,
            TEXT_BUILDER_APPEND_INT,
        ] {
            e.register_double(address, |_, a| Ret {
                eax: a[0],
                ..Ret::default()
            });
        }
        for address in [
            TEXT_BUILDER_CONSTRUCT,
            TEXT_BUILDER_DESTRUCT,
            STRING_BUF_CONSTRUCT,
            STRING_BUF_DESTRUCT,
            STRING_BUF_ASSIGN,
            STRING_BUF_FORMAT,
        ] {
            answer(e, address, 0);
        }
    }

    const SINK_SLOT_DOUBLE: u32 = 0x0900_0020;

    #[test]
    fn hk_bsd_socket_connect() {
        Diff::new(
            entry!(0x00da_2ec0, hkbsdsocket_link::hk_bsd_socket_connect(Ptr, u32, u32) -> u32),
        )
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            memory_doubles(e);
            answer(e, INET_ADDR, 0x0100_000a);
            let _seen = capture(e, CONNECT, 1, 16, 0);
            let socket = socket_object(e, 3);
            let host = e.mem.alloc(16);
            e.mem.set_cstr(host, b"10.0.0.1");
            args![socket, host, 0x1234_0050u32 + case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00cb_1280, 0x00ee_6d74, 0x00da_2eb0, 0x00ee_6d6e, 0x00ee_6d62])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_bsd_socket_poll_for_new_client() {
        Diff::new(
            entry!(0x00da_3230, hkbsdsocket_link::hk_bsd_socket_poll_for_new_client(Ptr) -> Ptr),
        )
        .goes_by_address(&[
            0x00cb_1600,
            0x00cc_05f0,
            0x00cc_00e0,
            0x00c8_5750,
            0x00da_30a0,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _block = poll_doubles(e, 1, 1, 9);
            let socket = socket_object(e, 5 + case.word(0));
            args![socket].to_vec()
        })
        .goes_by_address(&[0x00ee_6dbc, 0x00ee_6db6, 0x00ee_6db0, 0x00cb_bd80, 0x00ee_6daa, 0x00ee_6da4, 0x00d6_1d00, 0x00ee_6d9e, 0x00cb_bd40])
        .run()
        .assert_same();
    }
}
mod hkbinarytagfilewriter_monitoring {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::binary_serialization::hkbinarytagfilewriter_monitoring;
    use engine_typed::havok::binary_serialization::TagfileWriter;
    #[test]
    fn writer_write_array_items() {
        Diff::new(entry!(
            0x00db_f930,
            hkbinarytagfilewriter_monitoring::writer_write_array_items(
                Ptr<TagfileWriter>,
                Ptr,
                i32,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let writer = e.mem.alloc(0x100);
            let array = e.mem.alloc(0x20);
            e.register_double(0x00db_ac10, |_, _| Ret {
                eax: 1,
                ..Ret::default()
            });
            e.register_double(0x00db_abb0, |e, a| {
                e.mem.set_u32(a[1], a[2] + 65);
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
            e.register_double(0x00db_ac90, |e, a| Ret {
                eax: e.mem.u32(a[0]),
                ..Ret::default()
            });
            e.register_double(0x00d6_05d0, |e, a| {
                let i = e.mem.u32(a[0]);
                e.mem.set_u32(a[0] + 4 + 4 * i, a[1]);
                e.mem.set_u32(a[0], i + 1);
                Ret::default()
            });
            args![writer, array, 3i32 - case.word(0) as i32].to_vec()
        })
        .goes_by_address(&[0x00db_ac10, 0x00db_abb0, 0x00db_ac90, 0x00d6_05d0])
        .run()
        .assert_same();
    }
}
mod hkbinarytagfilereader_numeric {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::binary_serialization::hkbinarytagfilereader_numeric;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARCHIVE_CONSTRUCT: u32 = 0x00dd_9130;

    const ARCHIVE_DESTRUCT: u32 = 0x00dd_91f0;

    const ARRAY_ELEMENT: u32 = 0x00db_ab90;

    const ARRAY_GET_CLASS: u32 = 0x00db_ac20;

    const ARRAY_GET_TYPE: u32 = 0x00db_ac10;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const ARRAY_SET_BYTES: u32 = 0x00db_ae10;

    const ARRAY_SET_FLOATS: u32 = 0x00db_ae80;

    const ARRAY_SET_SIZE: u32 = 0x00db_abe0;

    const ARRAY_SWIZZLE_MEMBER: u32 = 0x00db_aea0;

    const CAPACITY_MASK: u32 = 0x3fff_ffff;

    const DATA_CLASS_ALL_MEMBER_INFO: u32 = 0x00db_aed0;

    const DATA_CLASS_CONSTRUCT: u32 = 0x00db_a650;

    const DATA_CLASS_DESTRUCT: u32 = 0x00db_a660;

    const DATA_CLASS_NUM_MEMBERS: u32 = 0x00db_a730;

    const DATA_OBJECT_CONSTRUCT: u32 = 0x00db_a760;

    const DATA_OBJECT_COPY: u32 = 0x00db_a780;

    const DATA_OBJECT_DESTRUCT: u32 = 0x00db_a7f0;

    const DATA_OBJECT_INDEX: u32 = 0x00db_a870;

    const EASY_ALLOC: u32 = 0x00c8_5690;

    const EASY_FREE: u32 = 0x00c8_56c0;

    const ELEMENT_AS_ARRAY: u32 = 0x00db_acd0;

    const ELEMENT_SET_INT: u32 = 0x00db_ada0;

    const ELEMENT_SET_OBJECT: u32 = 0x00db_ad00;

    const ELEMENT_SET_STRING: u32 = 0x00db_adc0;

    const ELEMENT_SET_VECTOR: u32 = 0x00db_ad60;

    const ERROR_BUILDER_APPEND: u32 = 0x00cc_01c0;

    const ERROR_BUILDER_CONSTRUCT: u32 = 0x00cb_1600;

    const ERROR_BUILDER_DESTRUCT: u32 = 0x00cc_00e0;

    const ERROR_SINK: u32 = 0x0126_8360;

    const HANDLE_RELEASE: u32 = 0x00db_ab70;

    const HANDLE_SET: u32 = 0x00db_ab50;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const NOT_OWNED: u32 = 0x8000_0000;

    const READ_ARRAY: u32 = 0x00dd_8fe0;

    const READ_RAW: u32 = 0x00dd_90d0;

    const VALUE_GET_TYPE: u32 = 0x00db_a920;

    const VALUE_SET_BYTE: u32 = 0x00db_aa30;

    const VALUE_SET_FLOAT: u32 = 0x00db_aab0;

    const VALUE_SET_INT_64: u32 = 0x00db_aa90;

    const VALUE_SET_OBJECT: u32 = 0x00db_aa50;

    const VALUE_SET_STRING: u32 = 0x00db_ab30;

    const VALUE_SET_VECTOR: u32 = 0x00db_ab10;

    fn externals(e: &mut Engine) {
        let heap = object_with_slots(e, &[(0x10, HEAP_FREE)]);
        let temporary = object_with_slots(e, &[(0xc, TEMP_ALLOC), (0x10, TEMP_FREE)]);
        let pool = e.mem.alloc(0x4000);
        let block = e.mem.alloc(0x20);
        e.mem.set_u32(block, pool);
        e.mem.set_u32(block + 0xc, temporary);
        e.mem.set_u32(block + 0x10, heap);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: block,
            ..Ret::default()
        });
        e.register_double(TEMP_ALLOC, |e, a| {
            let size = e.mem.u32(a[1]);
            Ret {
                eax: e.mem.alloc(size.max(4)),
                ..Ret::default()
            }
        });
        e.register_double(EASY_ALLOC, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        fn grow(e: &mut Engine, array: u32, capacity: u32, element: u32) {
            let block = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for i in 0..e.mem.u32(array + 4) * element {
                let byte = e.mem.u8(old + i);
                e.mem.set_u8(block + i, byte);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, capacity);
        }
        e.register_double(ARRAY_RESERVE, |e, a| {
            grow(e, a[1], a[2], a[3]);
            Ret::default()
        });
        e.register_double(ARRAY_RESERVE_MORE, |e, a| {
            let capacity = (e.mem.u32(a[1] + 8) & CAPACITY_MASK) + 4;
            grow(e, a[1], capacity, a[2]);
            Ret::default()
        });
        for address in [ARRAY_ELEMENT, DATA_OBJECT_INDEX, ARRAY_SWIZZLE_MEMBER] {
            e.register_double(address, |_, a| Ret {
                eax: a[1],
                ..Ret::default()
            });
        }
        let go_on = e.mem.alloc(4);
        e.mem.set_u32(go_on, 1);
        answer(e, CHECK_STATUS, go_on);
        answer(e, BUILD_CLASS, 0x0c1a_5500);
        answer(e, CREATE_OBJECT, 0x0b0b_0001);
        answer(e, MAKE_ARRAY, 0x0a0a_0001);
        let sink = object_with_slots(e, &[(0xc, SINK)]);
        e.mem.set_u32(ERROR_SINK, sink);
        nothing(
            e,
            &[
                TEMP_FREE,
                HEAP_FREE,
                ADD_MEMBER,
                SINK,
                EASY_FREE,
                ARCHIVE_CONSTRUCT,
                ARCHIVE_DESTRUCT,
                DATA_CLASS_CONSTRUCT,
                DATA_CLASS_DESTRUCT,
                DATA_CLASS_NUM_MEMBERS,
                DATA_CLASS_ALL_MEMBER_INFO,
                DATA_OBJECT_CONSTRUCT,
                DATA_OBJECT_COPY,
                DATA_OBJECT_DESTRUCT,
                VALUE_GET_TYPE,
                VALUE_SET_BYTE,
                VALUE_SET_INT_64,
                VALUE_SET_FLOAT,
                VALUE_SET_VECTOR,
                VALUE_SET_OBJECT,
                VALUE_SET_STRING,
                HANDLE_SET,
                HANDLE_RELEASE,
                ARRAY_GET_TYPE,
                ARRAY_SET_SIZE,
                ARRAY_GET_CLASS,
                ARRAY_SET_BYTES,
                ARRAY_SET_FLOATS,
                ELEMENT_SET_INT,
                ELEMENT_SET_VECTOR,
                ELEMENT_SET_OBJECT,
                ELEMENT_SET_STRING,
                ELEMENT_AS_ARRAY,
                ERROR_BUILDER_CONSTRUCT,
                ERROR_BUILDER_APPEND,
                ERROR_BUILDER_DESTRUCT,
            ],
        );
    }

    fn feed(e: &mut Engine, stream: [u8; 8]) -> Input {
        let input: Input = Rc::new(RefCell::new(stream.into_iter().collect()));
        let reads = Rc::clone(&input);
        e.register_double(READ_ARRAY, move |e, a| {
            for i in 0..a[2].wrapping_mul(a[3]) {
                let byte = reads.borrow_mut().pop_front().expect("the input is empty");
                e.mem.set_u8(a[1] + i, byte);
            }
            Ret::default()
        });
        let raw = Rc::clone(&input);
        e.register_double(READ_RAW, move |e, a| {
            for i in 0..a[2] {
                let byte = raw.borrow_mut().pop_front().expect("the input is empty");
                e.mem.set_u8(a[1] + i, byte);
            }
            Ret::default()
        });
        input
    }

    fn reader(e: &mut Engine) -> (u32, u32) {
        let builder = object_with_slots(
            e,
            &[
                (0xc, BUILD_CLASS),
                (0x10, CREATE_OBJECT),
                (0x14, MAKE_ARRAY),
                (0x18, CHECK_STATUS),
                (0x24, ADD_MEMBER),
            ],
        );
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x10, builder);
        for array in [0x18u32, 0x24, 0x30] {
            set_array(e, this + array, 0, 0, NOT_OWNED);
        }
        (this, builder)
    }

    const ADD_MEMBER: u32 = 0x0900_0224;

    const BUILD_CLASS: u32 = 0x0900_020c;

    const CHECK_STATUS: u32 = 0x0900_0218;

    const CREATE_OBJECT: u32 = 0x0900_0210;

    const HEAP_FREE: u32 = 0x0900_0110;

    type Input = Rc<RefCell<std::collections::VecDeque<u8>>>;

    const MAKE_ARRAY: u32 = 0x0900_0214;

    const SINK: u32 = 0x0900_030c;

    const TEMP_ALLOC: u32 = 0x0900_000c;

    const TEMP_FREE: u32 = 0x0900_0010;

    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }

    fn nothing(e: &mut Engine, addresses: &[u32]) {
        for address in addresses {
            e.register_double(*address, |_, _| Ret::default());
        }
    }

    fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x80);
        for (offset, target) in slots {
            e.mem.set_u32(vtable + offset, *target);
        }
        let object = e.mem.alloc(0x40);
        e.mem.set_u32(object, vtable);
        object
    }

    fn set_array(e: &mut Engine, array: u32, data: u32, size: u32, capacity: u32) {
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, size);
        e.mem.set_u32(array + 8, capacity);
    }

    #[test]
    fn read_object_tree() {
        Diff::new(
            entry!(0x00dc_6e50, hkbinarytagfilereader_numeric::read_object_tree(u32, u32) -> u32),
        )
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            externals(e);
            let (this, _) = reader(e);

            let _input = feed(
                e,
                (0xd011_face_0000_0000u64 + case.word(0) as u64).to_le_bytes(),
            );
            let out = e.mem.alloc(8);
            args![this, out].to_vec()
        })
        .goes_by_address(&[
            0x00dd_8fe0,
            0x00cb_1600,
            0x00cc_01c0,
            0x00cc_00e0,
            0x00db_a760,
        ])
        .run()
        .assert_same();
    }
}
mod hkbinarytagfilereader_query {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::binary_serialization::hkbinarytagfilereader_query;
    use std::cell::RefCell;
    use std::rc::Rc;
    const READ_ARRAY: u32 = 0x00dd_8fe0;

    const READ_RAW: u32 = 0x00dd_90d0;

    const SHIFT_LEFT_64: u32 = 0x00ec_7810;

    fn allshl_double(e: &mut Engine) {
        e.register(SHIFT_LEFT_64, |_, a| {
            let value = u64::from(a[0]) | (u64::from(a[1]) << 32);
            let count = a[2] as u8;
            (if count >= 0x40 { 0 } else { value << count }).into_ret()
        });
    }

    fn feed(e: &mut Engine, stream: Vec<u8>) -> Input {
        let input: Input = Rc::new(RefCell::new(stream.into_iter().collect()));
        let reads = Rc::clone(&input);
        e.register_double(READ_ARRAY, move |e, a| {
            for i in 0..a[2].wrapping_mul(a[3]) {
                let byte = reads.borrow_mut().pop_front().expect("the input is empty");
                e.mem.set_u8(a[1] + i, byte);
            }
            Ret::default()
        });
        let raw = Rc::clone(&input);
        e.register_double(READ_RAW, move |e, a| {
            for i in 0..a[2] {
                let byte = raw.borrow_mut().pop_front().expect("the input is empty");
                e.mem.set_u8(a[1] + i, byte);
            }
            Ret::default()
        });
        input
    }

    type Input = Rc<RefCell<std::collections::VecDeque<u8>>>;

    #[test]
    fn read_int_32() {
        Diff::new(entry!(0x00dc_5bd0, hkbinarytagfilereader_query::read_int_32(u32) -> u32))
            .goes_by_address(&[0x00dd_8fe0])
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                allshl_double(e);
                let this = e.mem.alloc(0x40);
                let _input = feed(e, vec![0b0001_0111 - case.word(0) as u8]);
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkbinarypackfilewriter_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::binary_serialization::hkbinarypackfilewriter_sdk;
    use engine_typed::havok::HAVOK;
    #[test]
    fn relocation_info_construct() {
        Diff::new(
            entry!(0x00db_d870, hkbinarypackfilewriter_sdk::relocation_info_construct(Ptr) -> Ptr),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let this = e.mem.alloc(0x40);
            for i in 0..13 {
                e.mem.set_u32(this + i * 4, 0xffff_ffff - case.word(0));
            }
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkbsdsocket_sdk {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::binary_serialization::hkbsdsocket_sdk;
    const NETWORK_STARTUP: u32 = 0x00ee_6d86;

    const REPORT_SINK: u32 = 0x0126_8360;

    const STRING_BUF_ASSIGN: u32 = 0x00d6_1c10;

    const STRING_BUF_CONSTRUCT: u32 = 0x00cb_bd80;

    const STRING_BUF_DESTRUCT: u32 = 0x00cb_bd40;

    const STRING_BUF_FORMAT: u32 = 0x00d6_1d00;

    const TEXT_BUILDER_APPEND: u32 = 0x00cc_01c0;

    const TEXT_BUILDER_APPEND_INT: u32 = 0x00cc_0280;

    const TEXT_BUILDER_APPEND_STRING_BUF: u32 = 0x00cc_05f0;

    const TEXT_BUILDER_CONSTRUCT: u32 = 0x00cb_1600;

    const TEXT_BUILDER_DESTRUCT: u32 = 0x00cc_00e0;

    fn answer(e: &mut Engine, address: u32, value: u32) {
        e.register_double(address, move |_, _| Ret {
            eax: value,
            ..Ret::default()
        });
    }

    fn text_doubles(e: &mut Engine, verdict: u32) {
        answer(e, SINK_SLOT_DOUBLE, verdict);
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, SINK_SLOT_DOUBLE);
        let sink = e.mem.alloc(8);
        e.mem.set_u32(sink, vtable);
        e.mem.set_u32(REPORT_SINK, sink);
        for address in [
            TEXT_BUILDER_APPEND,
            TEXT_BUILDER_APPEND_STRING_BUF,
            TEXT_BUILDER_APPEND_INT,
        ] {
            e.register_double(address, |_, a| Ret {
                eax: a[0],
                ..Ret::default()
            });
        }
        for address in [
            TEXT_BUILDER_CONSTRUCT,
            TEXT_BUILDER_DESTRUCT,
            STRING_BUF_CONSTRUCT,
            STRING_BUF_DESTRUCT,
            STRING_BUF_ASSIGN,
            STRING_BUF_FORMAT,
        ] {
            answer(e, address, 0);
        }
    }

    const SINK_SLOT_DOUBLE: u32 = 0x0900_0020;

    #[test]
    fn hk_bsd_network_init() {
        Diff::new(entry!(0x00da_2ff0, hkbsdsocket_sdk::hk_bsd_network_init()))
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                text_doubles(e, 0);
                answer(e, NETWORK_STARTUP, case.word(0));
                args![].to_vec()
            })
            .goes_by_address(&[0x00ee_6d86])
            .run()
            .assert_same();
    }
}
mod hkbinarytagfilewriter_streaming {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::binary_serialization::hkbinarytagfilewriter_streaming;
    #[test]
    fn writer_worth_writing_data_object_value() {
        Diff::new(entry!(0x00db_e980, hkbinarytagfilewriter_streaming::writer_worth_writing_data_object_value(Ptr, Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let value = e.mem.alloc(8);
                let writer = e.mem.alloc(8);
                e.register_double(0x00db_a920, |_, _| Ret {
                    eax: 2,
                    ..Ret::default()
                });
                let result = 13+case.word(0); e.register_double(0x00db_a990, move |_, _| Ret {
                    eax: result,
                    ..Ret::default()
                });

                args![writer, value].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn writer_worth_writing_data_array_value() {
        Diff::new(entry!(0x00db_eab0, hkbinarytagfilewriter_streaming::writer_worth_writing_data_array_value(Ptr, Ptr) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let value = e.mem.alloc(8);
                let writer = e.mem.alloc(8);
                e.register_double(0x00db_ac40, |_, _| Ret {
                    eax: 2,
                    ..Ret::default()
                });
                let result = 13+case.word(0); e.register_double(0x00db_ac90, move |_, _| Ret {
                    eax: result,
                    ..Ret::default()
                });

                args![writer, value].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkbinarytagfilewriter_traversal {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::binary_serialization::hkbinarytagfilewriter_traversal;
    use engine_typed::havok::binary_serialization::ListenerCache;
    const ARRAY_GROW: u32 = 0x00c9_0940;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const CAPACITY_MASK: u32 = 0x3fff_ffff;

    const DATA_OBJECT_ACCEPTED: u32 = 0x00db_af90;

    const DATA_OBJECT_CONSTRUCT: u32 = 0x00db_a760;

    const DATA_OBJECT_CONSTRUCT_COPY: u32 = 0x00db_a780;

    const DATA_OBJECT_DESTRUCT: u32 = 0x00db_a7f0;

    const DATA_OBJECT_GET_HANDLE: u32 = 0x00db_a810;

    const DATA_OBJECT_IS_NULL: u32 = 0x00db_a980;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_SET: u32 = 0x00ec_61c0;

    fn calls(e: &Engine, address: u32) -> Vec<Vec<u32>> {
        e.call_log
            .as_ref()
            .map(|log| {
                log.iter()
                    .filter(|(a, _)| *a == address)
                    .map(|(_, words)| words.clone())
                    .collect()
            })
            .unwrap_or_default()
    }

    fn empty_cache(e: &mut Engine, listener: u32) -> u32 {
        let cache = e.mem.alloc(0x1c);
        e.call(0x00dc_0380, &args![cache, listener]);
        cache
    }

    fn install_arrays(e: &mut Engine) {
        e.register(ARRAY_RESERVE, |e, a| {
            reallocate(e, a[1], a[2], a[3]);
            Ret::default()
        });
        e.register(ARRAY_GROW, |e, a| {
            let capacity = (e.mem.u32(a[1] + 8) & CAPACITY_MASK) * 2;
            reallocate(e, a[1], capacity.max(4), a[2]);
            Ret::default()
        });
        e.register(MEM_SET, |e, a| {
            let zeroes = vec![a[1] as u8; a[2] as usize];
            e.mem.write(a[0], &zeroes);
            Ret::default()
        });
    }

    fn install_listener(e: &mut Engine, accepted: bool) -> u32 {
        let vtable = e.mem.alloc(0x20);
        e.mem.set_u32(vtable + 0xc, 0x0900_0300);
        e.register(0x0900_0300, |e, a| {
            e.mem.set_u32(a[1], 0x99);
            Ret::default()
        });
        let listener = e.mem.alloc(8);
        e.mem.set_u32(listener, vtable);
        e.register_double(DATA_OBJECT_ACCEPTED, move |_, _| ret(u32::from(accepted)));
        listener
    }

    fn install_object_handles(e: &mut Engine) {
        e.register(DATA_OBJECT_IS_NULL, |e, a| {
            ret(u32::from(e.mem.u32(a[0]) == 0))
        });
        e.register(DATA_OBJECT_GET_HANDLE, |e, a| {
            let implementation = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], implementation);
            e.mem.set_u32(a[1] + 4, 0);
            ret(a[1])
        });
        e.register(DATA_OBJECT_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            ret(a[0])
        });
        e.register(DATA_OBJECT_CONSTRUCT_COPY, |e, a| {
            let implementation = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], implementation);
            ret(a[0])
        });
        e.register(DATA_OBJECT_DESTRUCT, |_, _| Ret::default());
    }

    fn install_router(e: &mut Engine) -> (u32, u32) {
        let mut objects = [0u32; 2];
        for (n, base) in [ALLOCATOR_GROWTH, ALLOCATOR_BLOCKS].into_iter().enumerate() {
            let vtable = e.mem.alloc(0x20);
            for slot in [4u32, 8, 0xc, 0x10] {
                e.mem.set_u32(vtable + slot, base + slot);
            }
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, vtable);
            objects[n] = object;
            e.register(base + 4, |e, a| ret(e.mem.alloc(a[1])));
            e.register(base + 8, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
            e.register(base + 0xc, |e, a| {
                let size = e.mem.u32(a[1]);
                ret(e.mem.alloc(size))
            });
            e.register(base + 0x10, |e, a| {
                e.mem.free(a[1]);
                Ret::default()
            });
        }
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0xc, objects[0]);
        e.mem.set_u32(router + 0x10, objects[1]);
        e.register_double(MEMORY_ROUTER, move |_, _| ret(router));
        (objects[0], objects[1])
    }

    const ALLOCATOR_BLOCKS: u32 = 0x0900_0200;

    const ALLOCATOR_GROWTH: u32 = 0x0900_0100;

    fn reallocate(e: &mut Engine, array: u32, capacity: u32, element_size: u32) {
        let old = e.mem.u32(array);
        let size = e.mem.u32(array + 4);
        let data = e.mem.alloc(capacity * element_size);
        if old != 0 {
            let bytes = e.mem.bytes(old, size * element_size);
            e.mem.write(data, &bytes);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 8, capacity);
    }

    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    #[test]
    fn writer_listener_cache_destructor() {
        Diff::new(entry!(
            0x00dc_03d0,
            hkbinarytagfilewriter_traversal::writer_listener_cache_destructor(Ptr<ListenerCache>)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0101_1000, 0x1000);
            e.map(0x010d_6000, 0x1000);

            let (_growth, _blocks) = install_router(e);
            install_arrays(e);
            install_object_handles(e);
            let listener = install_listener(e, true);
            let cache = empty_cache(e, listener);
            let out = e.mem.alloc(4);
            for handle in [0x42u32, 0x43 + case.word(0)] {
                let object = e.mem.alloc(4);
                e.mem.set_u32(object, handle);
                e.call(0x00db_edd0, &args![cache, out, object]);
            }

            let data = e.mem.u32(cache + 0x10);
            let _capacity = e.mem.u32(cache + 0x18);
            let _elements = [e.mem.u32(data), e.mem.u32(data + 4)];
            let _table = e.mem.u32(cache + 4);
            let _destructs = calls(e, DATA_OBJECT_DESTRUCT).len();
            args![cache].to_vec()
        })
        .goes_by_address(&[0x00db_a7f0, 0x00c8_5750, 0x00db_e950])
        .run()
        .assert_same();
    }
}
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
