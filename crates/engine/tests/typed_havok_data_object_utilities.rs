//! Differential fixtures for Havok data object utilities.
use engine as _;
mod hkdataobjectutil_agent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::data_object_utilities::hkdataobjectutil_agent;
    use engine_typed::havok::data_object_utilities::Cloner;
    use engine_typed::havok::object_patches::HkMapBase;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const ARRAY_GROW: u32 = 0x00c9_0940;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_VALUE_AS_ARRAY: u32 = 0x00db_acd0;

    const ARRAY_VALUE_AS_INT: u32 = 0x00db_ac90;

    const ARRAY_VALUE_AS_OBJECT: u32 = 0x00db_aca0;

    const ARRAY_VALUE_AS_REAL: u32 = 0x00db_ac80;

    const ARRAY_VALUE_AS_STRING: u32 = 0x00db_ac70;

    const ARRAY_VALUE_AS_VEC: u32 = 0x00db_ac50;

    const CAPACITY_MASK: u32 = 0x3fff_ffff;

    const CLASS_GET_DECLARED_MEMBER: u32 = 0x00d4_6f80;

    const CLASS_GET_DESCRIBED_VERSION: u32 = 0x00d4_7120;

    const CLASS_GET_NAME: u32 = 0x00d4_6d40;

    const CLASS_GET_NUM_DECLARED_MEMBERS: u32 = 0x00d4_6f70;

    const CLASS_GET_OBJECT_SIZE: u32 = 0x00d4_70d0;

    const CLASS_GET_PARENT: u32 = 0x00d4_6d50;

    const CLASS_HAS_VTABLE: u32 = 0x00d4_70f0;

    const CLASS_IS_SUPER_CLASS: u32 = 0x00d4_6d80;

    const DATA_ARRAY_DESTRUCT: u32 = 0x00db_ab70;

    const DATA_ARRAY_ELEMENT: u32 = 0x00db_ab90;

    const DATA_ARRAY_ELEMENT_OV2: u32 = 0x00db_abb0;

    const DATA_ARRAY_GET_SIZE: u32 = 0x00db_ac00;

    const DATA_CLASS_CONSTRUCT: u32 = 0x00db_a650;

    const DATA_CLASS_DESTRUCT: u32 = 0x00db_a660;

    const DATA_CLASS_GET_ALL_MEMBER_INFO: u32 = 0x00db_aed0;

    const DATA_CLASS_GET_NAME: u32 = 0x00db_a680;

    const DATA_CLASS_GET_NUM_MEMBERS: u32 = 0x00db_a730;

    const DATA_CLASS_GET_PARENT: u32 = 0x00db_a6a0;

    const DATA_CLASS_GET_VERSION: u32 = 0x00db_a690;

    const DATA_CLASS_IS_NULL: u32 = 0x00db_a670;

    const DATA_OBJECT_DESTRUCT: u32 = 0x00db_a7f0;

    const DATA_OBJECT_GET_CLASS: u32 = 0x00db_a850;

    const DATA_OBJECT_GET_HANDLE: u32 = 0x00db_a810;

    const DATA_OBJECT_HAS_MEMBER: u32 = 0x00db_a910;

    const DATA_OBJECT_IS_NULL: u32 = 0x00db_a980;

    const DATA_OBJECT_MEMBER_VALUE: u32 = 0x00db_a870;

    const DATA_OBJECT_MEMBER_VALUE_OV2: u32 = 0x00db_a890;

    const MEMBER_CALL_00D86BC0: u32 = 0x00d8_6bc0;

    const MEMBER_GET_ATTRIBUTE: u32 = 0x00d8_6960;

    const MEMBER_GET_CLASS: u32 = 0x00d8_6920;

    const MEMBER_GET_CSTYLE_ARRAY_SIZE: u32 = 0x00d8_6940;

    const MEMBER_GET_SIZE_IN_BYTES: u32 = 0x00d8_6980;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_SET: u32 = 0x00cb_1280;

    const OBJECT_VALUE_AS_ARRAY: u32 = 0x00db_afb0;

    const OBJECT_VALUE_AS_INT: u32 = 0x00db_a990;

    const OBJECT_VALUE_AS_OBJECT: u32 = 0x00db_a9d0;

    const OBJECT_VALUE_AS_REAL: u32 = 0x00db_aa00;

    const OBJECT_VALUE_AS_STRING: u32 = 0x00db_a9c0;

    const OBJECT_VALUE_AS_VEC: u32 = 0x00db_a9a0;

    const POINTER_MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;

    const POINTER_MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;

    const POINTER_MAP_RESERVE: u32 = 0x00cb_1fe0;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const STRING_COMPARE: u32 = 0x00cb_0fa0;

    const STRING_DUP: u32 = 0x00cb_1410;

    struct Fixture<'a> {
        e: &'a mut Engine,
        model: Shared<Model>,
    }

    impl Fixture<'_> {
        fn array(&mut self, kind: u32, class: u32, elements: Vec<Val>) -> u32 {
            let mut model = self.model.borrow_mut();
            model.arrays.push(ArrayModel {
                kind,
                class,
                elements,
                view: Vec::new(),
            });
            model.arrays.len() as u32
        }
        fn class(&mut self, name: u32, members: Vec<MemberModel>) -> u32 {
            let mut model = self.model.borrow_mut();
            model.classes.push(ClassModel {
                name,
                parent: 0,
                version: 1,
                members,
            });
            model.classes.len() as u32
        }

        fn member(&mut self, name: u32, type_word: u32, class: u32, tuple: u32) -> MemberModel {
            MemberModel {
                name,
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
    enum Val {
        Int(i32),
        Real(f32),
        Text(u32),
        Object(u32),
        Array(u32),
        /// A pointer to floats in game memory.
        Vector(u32),
    }

    #[derive(Default)]
    struct Model {
        classes: Vec<ClassModel>,
        objects: Vec<ObjectModel>,
        arrays: Vec<ArrayModel>,
    }
    impl Model {
        fn member_index(&self, object: u32, name: u32) -> Option<u32> {
            let class = self.objects[object as usize - 1].class;
            let members = &self.classes[class as usize - 1].members;
            members
                .iter()
                .position(|m| m.name == name)
                .map(|n| n as u32)
        }
        fn set_value(&mut self, container: u32, index: u32, in_array: bool, value: Val) {
            if in_array {
                let array = &mut self.arrays[container as usize - 1];
                if let Some(&(object, member)) = array.view.get(index as usize) {
                    self.objects[object as usize - 1].values[member as usize] = value;
                } else {
                    array.elements[index as usize] = value;
                }
            } else {
                self.objects[container as usize - 1].values[index as usize] = value;
            }
        }
        fn value(&self, container: u32, index: u32, in_array: bool) -> Val {
            if in_array {
                let array = &self.arrays[container as usize - 1];
                if let Some(&(object, member)) = array.view.get(index as usize) {
                    return self.objects[object as usize - 1].values[member as usize].clone();
                }
                array.elements[index as usize].clone()
            } else {
                self.objects[container as usize - 1].values[index as usize].clone()
            }
        }
    }

    #[derive(Default)]
    struct Natives {
        classes: std::collections::HashMap<u32, NativeClass>,
        by_name: std::collections::HashMap<u32, u32>,
        sizes_in_bytes: std::collections::HashMap<u32, i32>,
    }

    const REGISTRY_SLOT: u32 = 0x0900_0500;

    type Shared<T> = Rc<RefCell<T>>;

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
        e.register(DATA_OBJECT_IS_NULL, |e, a| {
            ret(u32::from(e.mem.u32(a[0]) == 0))
        });
        e.register(DATA_OBJECT_GET_HANDLE, |e, a| {
            let implementation = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], implementation);
            e.mem.set_u32(a[1] + 4, 0);
            ret(a[1])
        });
        e.register(DATA_OBJECT_DESTRUCT, |_, _| Ret::default());
        let m = Rc::clone(model);
        e.register_double(DATA_OBJECT_GET_CLASS, move |e, a| {
            let id = e.mem.u32(a[0]);
            let class = m.borrow().objects[id as usize - 1].class;
            e.mem.set_u32(a[1], class);
            ret(a[1])
        });
        for address in [DATA_OBJECT_MEMBER_VALUE, DATA_OBJECT_MEMBER_VALUE_OV2] {
            let m = Rc::clone(model);
            e.register_double(address, move |e, a| {
                let id = e.mem.u32(a[0]);
                let index = m.borrow().member_index(id, a[2]).unwrap();
                e.mem.set_u32(a[1], id);
                e.mem.set_u32(a[1] + 4, index);
                ret(a[1])
            });
        }
        let m = Rc::clone(model);
        e.register_double(DATA_OBJECT_HAS_MEMBER, move |e, a| {
            let id = e.mem.u32(a[0]);
            ret(u32::from(m.borrow().member_index(id, a[1]).is_some()))
        });
        for in_array in [false, true] {
            let (as_int, as_real, as_object, as_string, as_array, as_vec) = if in_array {
                (
                    ARRAY_VALUE_AS_INT,
                    ARRAY_VALUE_AS_REAL,
                    ARRAY_VALUE_AS_OBJECT,
                    ARRAY_VALUE_AS_STRING,
                    ARRAY_VALUE_AS_ARRAY,
                    ARRAY_VALUE_AS_VEC,
                )
            } else {
                (
                    OBJECT_VALUE_AS_INT,
                    OBJECT_VALUE_AS_REAL,
                    OBJECT_VALUE_AS_OBJECT,
                    OBJECT_VALUE_AS_STRING,
                    OBJECT_VALUE_AS_ARRAY,
                    OBJECT_VALUE_AS_VEC,
                )
            };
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
        e.register(DATA_CLASS_IS_NULL, |e, a| {
            ret(u32::from(e.mem.u32(a[0]) == 0))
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
        let m = Rc::clone(model);
        e.register_double(DATA_CLASS_GET_NUM_MEMBERS, move |e, a| {
            let id = e.mem.u32(a[0]);
            ret(m.borrow().classes[id as usize - 1].members.len() as u32)
        });
        let m = Rc::clone(model);
        e.register_double(DATA_CLASS_GET_ALL_MEMBER_INFO, move |e, a| {
            let id = e.mem.u32(a[0]);
            let data = e.mem.u32(a[1]);
            let model = m.borrow();
            for (n, member) in model.classes[id as usize - 1].members.iter().enumerate() {
                let record = data + 0x14 * n as u32;
                e.mem.set_u32(record, member.name);
                e.mem.set_u32(record + 8, member.type_word);
                e.mem.set_u32(record + 0xc, member.class);
                e.mem.set_u32(record + 0x10, member.tuple);
            }
            Ret::default()
        });
        let m = Rc::clone(model);
        e.register_double(DATA_ARRAY_GET_SIZE, move |e, a| {
            let id = e.mem.u32(a[0]);
            ret(m.borrow().arrays[id as usize - 1].elements.len() as u32)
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

        view: Vec<(u32, u32)>,
    }

    struct ClassModel {
        name: u32,
        parent: u32,
        version: i32,
        members: Vec<MemberModel>,
    }

    struct NativeClass {
        name: u32,
        parent: u32,
        members: Vec<u32>,
        size: u32,
    }

    struct ObjectModel {
        class: u32,
        values: Vec<Val>,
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

    const DATA_CLASS_GET_WORLD: u32 = 0x00db_a6c0;

    const ARRAY_VALUE_GET_TYPE: u32 = 0x00db_ac40;

    const ARRAY_VALUE_SET_INT: u32 = 0x00db_ada0;

    const ARRAY_VALUE_SET_OBJECT: u32 = 0x00db_ad00;

    const ARRAY_VALUE_SET_REAL: u32 = 0x00db_ad20;

    const ARRAY_VALUE_SET_STRING: u32 = 0x00db_adc0;

    const ARRAY_VALUE_SET_VEC: u32 = 0x00db_ad60;

    const DATA_ARRAY_CONSTRUCT: u32 = 0x00db_ab50;

    const DATA_ARRAY_GET_CLASS: u32 = 0x00db_ac20;

    const DATA_ARRAY_GET_TYPE: u32 = 0x00db_ac10;

    const DATA_ARRAY_SET_SIZE: u32 = 0x00db_abe0;

    const DATA_ARRAY_SWIZZLE_OBJECT_MEMBER: u32 = 0x00db_aea0;

    const DATA_CLASS_GET_CINFO: u32 = 0x00db_afe0;

    const DATA_OBJECT_CONSTRUCT: u32 = 0x00db_a760;

    const DATA_OBJECT_CONSTRUCT_COPY: u32 = 0x00db_a780;

    const OBJECT_MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00d5_f640;

    const OBJECT_VALUE_GET_TYPE: u32 = 0x00db_a920;

    const OBJECT_VALUE_SET_INT: u32 = 0x00db_aa30;

    const OBJECT_VALUE_SET_OBJECT: u32 = 0x00db_aa50;

    const OBJECT_VALUE_SET_REAL: u32 = 0x00db_aab0;

    const OBJECT_VALUE_SET_STRING: u32 = 0x00db_ab30;

    const OBJECT_VALUE_SET_VEC: u32 = 0x00db_ab10;

    fn router_allocator(e: &mut Engine, field: u32) -> u32 {
        let router = e.call(MEMORY_ROUTER, &args![]).u32();
        e.mem.u32(router + field)
    }

    fn install_clone(f: &mut Fixture) -> Worlds {
        let state: Shared<CloneState> = Rc::new(RefCell::new(CloneState::default()));
        let model = Rc::clone(&f.model);
        let e = &mut f.e;
        e.map(0x1000, 0x2000);

        let vtable = e.mem.alloc(0x40);
        for (slot, double) in [
            (8, CLASS_NAME_SLOT),
            (0x24, CLASS_COUNT_SLOT),
            (0x28, CLASS_MEMBER_SLOT),
        ] {
            e.mem.set_u32(vtable + slot, double);
        }
        let m = Rc::clone(&model);
        e.register_double(CLASS_NAME_SLOT, move |_, a| {
            ret(m.borrow().classes[a[0] as usize - 1].name)
        });
        let m = Rc::clone(&model);
        e.register_double(CLASS_COUNT_SLOT, move |_, a| {
            ret(m.borrow().classes[a[0] as usize - 1].members.len() as u32)
        });
        let m = Rc::clone(&model);
        e.register_double(CLASS_MEMBER_SLOT, move |e, a| {
            let model = m.borrow();
            let member = &model.classes[a[0] as usize - 1].members[a[1] as usize];
            e.mem.set_u32(a[2], member.name);
            e.mem.set_u32(a[2] + 8, member.type_word);
            e.mem.set_u32(a[2] + 0xc, member.class);
            e.mem.set_u32(a[2] + 0x10, member.tuple);
            Ret::default()
        });

        let source = world_object(e, &[(0x1c, SOURCE_CONTENTS_SLOT), (0x24, SOURCE_FIND_SLOT)]);
        let destination = world_object(
            e,
            &[
                (0xc, DESTINATION_DEFINE_SLOT),
                (0x10, DESTINATION_OBJECT_SLOT),
                (0x14, DESTINATION_ARRAY_SLOT),
                (0x24, DESTINATION_FIND_SLOT),
                (0x28, DESTINATION_GET_OBJECT_SLOT),
            ],
        );
        let s = Rc::clone(&state);
        e.register_double(SOURCE_CONTENTS_SLOT, move |e, a| {
            e.mem.set_u32(a[1], s.borrow().contents);
            ret(a[1])
        });
        for (slot, in_destination) in [(SOURCE_FIND_SLOT, false), (DESTINATION_FIND_SLOT, true)] {
            let (m, s) = (Rc::clone(&model), Rc::clone(&state));
            e.register_double(slot, move |e, a| {
                let made = s.borrow().made.clone();
                ret(find_named(e, &m.borrow(), &made, in_destination, a[1]))
            });
        }
        let (m, s) = (Rc::clone(&model), Rc::clone(&state));
        e.register_double(DESTINATION_DEFINE_SLOT, move |e, a| {
            let token = e.mem.u32(a[1]);
            let (name, parent, members) = {
                let model = m.borrow();
                let class = &model.classes[token as usize - 1];
                let parent = if class.parent == 0 {
                    0
                } else {
                    let parent_name = model.classes[class.parent as usize - 1].name;
                    find_named(e, &model, &s.borrow().made, true, parent_name)
                };
                let members: Vec<MemberModel> = class
                    .members
                    .iter()
                    .map(|member| MemberModel {
                        name: member.name,
                        type_word: member.type_word,
                        class: 0,
                        tuple: member.tuple,
                    })
                    .collect();
                (class.name, parent, members)
            };
            let id = push_spaced_class(
                &mut m.borrow_mut(),
                ClassModel {
                    name,
                    parent,
                    version: 1,
                    members,
                },
            );
            e.mem.set_u32(id, vtable);
            let mut state = s.borrow_mut();
            state.made.push(id);
            state.defined.push(e.mem.cstr(name));
            Ret::default()
        });
        let m = Rc::clone(&model);
        e.register_double(DESTINATION_OBJECT_SLOT, move |e, a| {
            let class = e.mem.u32(a[1]);
            let mut model = m.borrow_mut();
            let count = model.classes[class as usize - 1].members.len();
            model.objects.push(ObjectModel {
                class,
                values: vec![Val::Int(0); count],
            });
            ret(model.objects.len() as u32)
        });
        let m = Rc::clone(&model);
        e.register_double(DESTINATION_ARRAY_SLOT, move |e, a| {
            let (object, name) = (e.mem.u32(a[1]), e.mem.u32(a[2]));
            let kind = e.mem.u32(a[2] + 8) & 0xf;
            let mut model = m.borrow_mut();
            model.arrays.push(ArrayModel {
                kind,
                class: 0,
                elements: Vec::new(),
                view: Vec::new(),
            });
            let array = model.arrays.len() as u32;
            let index = model.member_index(object, name).unwrap();
            model.objects[object as usize - 1].values[index as usize] = Val::Array(array);
            ret(array)
        });
        e.register(DESTINATION_GET_OBJECT_SLOT, |e, a| {
            let id = e.mem.u32(a[2]);
            e.mem.set_u32(a[1], id);
            ret(a[1])
        });

        e.register(DATA_OBJECT_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            ret(a[0])
        });
        e.register(DATA_OBJECT_CONSTRUCT_COPY, |e, a| {
            let id = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], id);
            ret(a[0])
        });
        e.register(DATA_ARRAY_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            ret(a[0])
        });
        e.register(DATA_CLASS_GET_CINFO, |e, a| {
            let id = e.mem.u32(a[0]);
            e.mem.set_u32(a[1], id);
            ret(a[1])
        });
        let s = Rc::clone(&state);
        e.register_double(DATA_CLASS_GET_WORLD, move |e, a| {
            let id = e.mem.u32(a[0]);
            ret(if s.borrow().made.contains(&id) {
                destination
            } else {
                source
            })
        });
        e.register_double(OBJECT_MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());

        let m = Rc::clone(&model);
        e.register_double(DATA_ARRAY_GET_TYPE, move |e, a| {
            let id = e.mem.u32(a[0]);
            ret(m.borrow().arrays[id as usize - 1].kind)
        });
        let m = Rc::clone(&model);
        e.register_double(DATA_ARRAY_GET_CLASS, move |e, a| {
            let id = e.mem.u32(a[0]);
            e.mem
                .set_u32(a[1], m.borrow().arrays[id as usize - 1].class);
            ret(a[1])
        });
        let m = Rc::clone(&model);
        e.register_double(DATA_ARRAY_SET_SIZE, move |e, a| {
            let id = e.mem.u32(a[0]) as usize;
            let mut model = m.borrow_mut();
            let (kind, class) = (model.arrays[id - 1].kind, model.arrays[id - 1].class);
            let wanted = a[1] as usize;
            while model.arrays[id - 1].elements.len() < wanted {
                let value = if kind == 9 {
                    let count = model.classes[class as usize - 1].members.len();
                    model.objects.push(ObjectModel {
                        class,
                        values: vec![Val::Int(0); count],
                    });
                    Val::Object(model.objects.len() as u32)
                } else {
                    Val::Int(0)
                };
                model.arrays[id - 1].elements.push(value);
            }
            model.arrays[id - 1].elements.truncate(wanted);
            Ret::default()
        });
        let m = Rc::clone(&model);
        e.register_double(DATA_ARRAY_SWIZZLE_OBJECT_MEMBER, move |e, a| {
            let id = e.mem.u32(a[0]) as usize;
            let mut model = m.borrow_mut();
            let view: Vec<(u32, u32)> = model.arrays[id - 1]
                .elements
                .iter()
                .map(|element| match element {
                    Val::Object(object) => (*object, model.member_index(*object, a[2]).unwrap()),
                    _ => panic!("not an array of structs"),
                })
                .collect();
            model.arrays.push(ArrayModel {
                kind: 0,
                class: 0,
                elements: vec![Val::Int(0); view.len()],
                view,
            });
            e.mem.set_u32(a[1], model.arrays.len() as u32);
            ret(a[1])
        });

        for (get_type, in_array) in [(ARRAY_VALUE_GET_TYPE, true), (OBJECT_VALUE_GET_TYPE, false)] {
            let m = Rc::clone(&model);
            e.register_double(get_type, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                ret(match m.borrow().value(container, index, in_array) {
                    Val::Int(_) => 2,
                    Val::Real(_) => 3,
                    Val::Vector(_) => 4,
                    Val::Object(_) => 8,
                    Val::Text(_) => 10,
                    Val::Array(_) => 0,
                })
            });
        }
        for in_array in [false, true] {
            let (set_int, set_real, set_vec, set_object, set_string) = if in_array {
                (
                    ARRAY_VALUE_SET_INT,
                    ARRAY_VALUE_SET_REAL,
                    ARRAY_VALUE_SET_VEC,
                    ARRAY_VALUE_SET_OBJECT,
                    ARRAY_VALUE_SET_STRING,
                )
            } else {
                (
                    OBJECT_VALUE_SET_INT,
                    OBJECT_VALUE_SET_REAL,
                    OBJECT_VALUE_SET_VEC,
                    OBJECT_VALUE_SET_OBJECT,
                    OBJECT_VALUE_SET_STRING,
                )
            };
            let m = Rc::clone(&model);
            e.register_double(set_int, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                m.borrow_mut()
                    .set_value(container, index, in_array, Val::Int(a[1] as i32));
                Ret::default()
            });
            let m = Rc::clone(&model);
            e.register_double(set_real, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                m.borrow_mut().set_value(
                    container,
                    index,
                    in_array,
                    Val::Real(f32::from_bits(a[1])),
                );
                Ret::default()
            });
            let m = Rc::clone(&model);
            e.register_double(set_vec, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                m.borrow_mut()
                    .set_value(container, index, in_array, Val::Vector(a[1]));
                Ret::default()
            });
            let m = Rc::clone(&model);
            e.register_double(set_object, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                let object = e.mem.u32(a[1]);
                m.borrow_mut()
                    .set_value(container, index, in_array, Val::Object(object));
                Ret::default()
            });
            let m = Rc::clone(&model);
            e.register_double(set_string, move |e, a| {
                let (container, index) = (e.mem.u32(a[0]), e.mem.u32(a[0] + 4));
                m.borrow_mut()
                    .set_value(container, index, in_array, Val::Text(a[1]));
                Ret::default()
            });
        }

        let cloner = e.mem.alloc(0x14);
        e.mem.set_u32(cloner, destination);
        e.mem.set_u32(cloner + 4, source);
        let objects: Ptr<HkMapBase> = Ptr::new(cloner + 8);
        e.set(objects, HkMapBase::m_elem, 0);
        e.set(objects, HkMapBase::m_numElems, 0);
        e.set(objects, HkMapBase::m_hashMod, -1);
        let allocator = router_allocator(e, 0x10);
        e.call(0x00dc_3bd0, &args![cloner + 8, allocator, 0u32]);
        Worlds { cloner }
    }

    const CLASS_COUNT_SLOT: u32 = 0x0900_0a24;

    const CLASS_MEMBER_SLOT: u32 = 0x0900_0a28;

    const CLASS_NAME_SLOT: u32 = 0x0900_0a08;

    #[derive(Default)]
    struct CloneState {
        made: Vec<u32>,

        defined: Vec<Vec<u8>>,

        contents: u32,
    }

    const DESTINATION_ARRAY_SLOT: u32 = 0x0900_0c14;

    const DESTINATION_DEFINE_SLOT: u32 = 0x0900_0c0c;

    const DESTINATION_FIND_SLOT: u32 = 0x0900_0c24;

    const DESTINATION_GET_OBJECT_SLOT: u32 = 0x0900_0c28;

    const DESTINATION_OBJECT_SLOT: u32 = 0x0900_0c10;

    const SOURCE_CONTENTS_SLOT: u32 = 0x0900_0b1c;

    const SOURCE_FIND_SLOT: u32 = 0x0900_0b24;

    struct Worlds {
        cloner: u32,
    }

    fn find_named(e: &Engine, model: &Model, made: &[u32], in_destination: bool, name: u32) -> u32 {
        let wanted = e.mem.cstr(name);
        (1..=model.classes.len() as u32)
            .filter(|id| made.contains(id) == in_destination)
            .find(|id| {
                let class = model.classes[*id as usize - 1].name;
                class != 0 && e.mem.cstr(class) == wanted
            })
            .unwrap_or(0)
    }

    fn push_spaced_class(model: &mut Model, class: ClassModel) -> u32 {
        while model.classes.len() < 0xfff || model.classes.len() % 8 != 7 {
            model.classes.push(ClassModel {
                name: 0,
                parent: 0,
                version: 0,
                members: Vec::new(),
            });
        }
        model.classes.push(class);
        model.classes.len() as u32
    }

    fn world_object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for &(slot, double) in slots {
            e.mem.set_u32(vtable + slot, double);
        }
        let world = e.mem.alloc(8);
        e.mem.set_u32(world, vtable);
        world
    }

    fn floats(e: &mut Engine, values: &[f32]) -> u32 {
        let block = e.mem.alloc(4 * values.len() as u32);
        for (n, value) in values.iter().enumerate() {
            e.mem.set_f32(block + 4 * n as u32, *value);
        }
        block
    }

    fn value_at(f: &mut Fixture, container: u32, index: u32) -> u32 {
        let block = f.e.mem.alloc(8);
        f.e.mem.set_u32(block, container);
        f.e.mem.set_u32(block + 4, index);
        block
    }

    #[test]
    fn cloner_copy_simple_value_object_value() {
        Diff::new(entry!(
            0x00dc_5ab0,
            hkdataobjectutil_agent::cloner_copy_simple_value_object_value(
                Ptr<Cloner>,
                u32,
                u32,
                Ptr,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let flag: u32 = 0;

            e.map(0x010d_6000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            install_router(e);
            install_arrays(e);
            let model: Shared<Model> = Rc::new(RefCell::new(Model::default()));
            install_model(e, &model);
            let natives: Shared<Natives> = Rc::new(RefCell::new(Natives {
                ..Natives::default()
            }));

            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_NAME, move |_, a| {
                ret(n.borrow().classes[&a[0]].name)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_PARENT, move |_, a| {
                ret(n.borrow().classes[&a[0]].parent)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_NUM_DECLARED_MEMBERS, move |_, a| {
                ret(n.borrow().classes[&a[0]].members.len() as u32)
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_DECLARED_MEMBER, move |_, a| {
                ret(n.borrow().classes[&a[0]].members[a[1] as usize])
            });
            let n = Rc::clone(&natives);
            e.register_double(CLASS_GET_OBJECT_SIZE, move |_, a| {
                ret(n.borrow().classes[&a[0]].size)
            });
            e.register(CLASS_GET_DESCRIBED_VERSION, |_, _| Ret::default());
            e.register(CLASS_HAS_VTABLE, |e, a| {
                e.mem.set_u8(a[1], 0);
                ret(a[1])
            });
            e.register(CLASS_IS_SUPER_CLASS, |e, a| {
                e.mem.set_u8(a[1], 0);
                ret(a[1])
            });
            e.register(MEMBER_GET_CLASS, |e, a| ret(e.mem.u32(a[0] + 4)));
            e.register(MEMBER_GET_CSTYLE_ARRAY_SIZE, |e, a| {
                ret(i32::from(e.mem.i16(a[0] + 0xe)) as u32)
            });
            let n = Rc::clone(&natives);
            e.register_double(MEMBER_GET_SIZE_IN_BYTES, move |_, a| {
                ret(n.borrow().sizes_in_bytes[&a[0]] as u32)
            });
            e.register(MEMBER_GET_ATTRIBUTE, |_, _| ret(0));
            e.register_double(MEMBER_CALL_00D86BC0, |_, _| Ret::default());

            let n = Rc::clone(&natives);
            e.register_double(REGISTRY_SLOT, move |_, a| {
                ret(n.borrow().by_name.get(&a[1]).copied().unwrap_or(0))
            });
            let registry_vtable = e.mem.alloc(0x20);
            e.mem.set_u32(registry_vtable + 0x10, REGISTRY_SLOT);
            let registry = e.mem.alloc(8);
            e.mem.set_u32(registry, registry_vtable);

            let references: Shared<std::collections::HashMap<u32, i32>> =
                Rc::new(RefCell::new(std::collections::HashMap::new()));
            let counts = Rc::clone(&references);
            e.register_double(ADD_REFERENCE, move |_, a| {
                *counts.borrow_mut().entry(a[0]).or_insert(0) += 1;
                Ret::default()
            });
            let counts = Rc::clone(&references);
            e.register_double(REMOVE_REFERENCE, move |_, a| {
                *counts.borrow_mut().entry(a[0]).or_insert(0) -= 1;
                Ret::default()
            });

            e.register_double(STRING_DUP, |e, a| {
                let copy = e.mem.alloc(16);
                let text = e.mem.cstr(a[0]);
                e.mem.set_cstr(copy, &text);
                ret(copy)
            });
            e.register(STRING_COMPARE, |e, a| {
                ret(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
            });
            e.register(POINTER_MAP_RESERVE, |_, _| Ret::default());
            e.register(POINTER_MAP_CLEAR_AND_DEALLOCATE, |_, _| Ret::default());
            e.register(POINTER_MAP_GET_WITH_DEFAULT, |_, a| ret(a[2]));
            let package = e.mem.alloc(0x80);
            let copier = e.mem.alloc(0x30);
            e.call(0x00dc_4f20, &args![copier, registry, flag]);
            e.mem.set_u32(copier + 4, package);

            let mut f = Fixture { e, model };
            let w = install_clone(&mut f);
            let names: Vec<u32> = ["i", "r", "v", "s", "a"]
                .iter()
                .map(|n| f.text(n))
                .collect();
            let members: Vec<MemberModel> = names.iter().map(|&n| f.member(n, 2, 0, 0)).collect();
            let class_name = f.text("Simple");
            let class = f.class(class_name, members);
            let vector = floats(f.e, &[1.0, 2.0, 3.0, 4.0]);
            let text = f.text("hello");
            let sub = f.array(2, 0, vec![]);
            let source = f.object(
                class,
                vec![
                    Val::Int(7),
                    Val::Real(1.5),
                    Val::Vector(vector),
                    Val::Text(text),
                    Val::Array(sub),
                ],
            );
            let destination = f.object(class, vec![Val::Int(0); 5]);

            let index = case.word(0);
            let value = value_at(&mut f, source, index);
            args![w.cloner, destination, index, value].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkdataobjectutil_callback {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::data_object_utilities::hkdataobjectutil_callback;
    use engine_typed::havok::data_object_utilities::Copier;
    const ARRAY_ACCESSORS: SimpleAccessors = SimpleAccessors {
        as_int: ARRAY_VALUE_AS_INT,
        as_real: ARRAY_VALUE_AS_REAL,
        as_vec: ARRAY_VALUE_AS_VEC,
        as_object: ARRAY_VALUE_AS_OBJECT,
        as_string: ARRAY_VALUE_AS_STRING,
    };

    const OBJECT_ACCESSORS: SimpleAccessors = SimpleAccessors {
        as_int: OBJECT_VALUE_AS_INT,
        as_real: OBJECT_VALUE_AS_REAL,
        as_vec: OBJECT_VALUE_AS_VEC,
        as_object: OBJECT_VALUE_AS_OBJECT,
        as_string: OBJECT_VALUE_AS_STRING,
    };

    const ARRAY_GROW: u32 = 0x00c9_0940;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const CAPACITY_MASK: u32 = 0x3fff_ffff;

    const CONVERT_MATRIX_3: u32 = 0x00c6_cd00;

    const CONVERT_MATRIX_3_B: u32 = 0x00c6_cd30;

    const CONVERT_MATRIX_4: u32 = 0x00c6_cd60;

    const DATA_OBJECT_DESTRUCT: u32 = 0x00db_a7f0;

    const DATA_OBJECT_IS_NULL: u32 = 0x00db_a980;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEM_SET: u32 = 0x00cb_1280;

    const STRING_DUP: u32 = 0x00cb_1410;

    struct SimpleAccessors {
        as_int: u32,
        as_real: u32,
        as_vec: u32,
        as_object: u32,
        as_string: u32,
    }

    struct SimpleValue {
        integer: u32,
        real: f32,
        vector: u32,
        object: u32,
        string: u32,
    }

    fn copier_block(e: &mut Engine, flag: u32) -> (u32, u32) {
        let copier = e.mem.alloc(0x30);
        let package = e.mem.alloc(0x80);
        e.mem.set_u32(copier + 4, package);
        e.mem.set_u32(copier + 8, flag);
        (copier, package)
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

    fn install_simple(e: &mut Engine, accessors: &SimpleAccessors, value: &SimpleValue) {
        let integer = value.integer;
        e.register_double(accessors.as_int, move |_, _| ret(integer));
        let real = value.real;
        e.register_double(accessors.as_real, move |_, _| Ret {
            st0: f64::from(real),
            ..Ret::default()
        });
        let vector = value.vector;
        e.register_double(accessors.as_vec, move |_, _| ret(vector));
        let object = value.object;
        e.register_double(accessors.as_object, move |e, a| {
            e.mem.set_u32(a[1], object);
            ret(a[1])
        });
        let string = value.string;
        e.register_double(accessors.as_string, move |_, _| ret(string));
        e.register(DATA_OBJECT_IS_NULL, |e, a| {
            ret(u32::from(e.mem.u32(a[0]) == 0))
        });
        e.register(DATA_OBJECT_DESTRUCT, |_, _| Ret::default());
    }

    fn ret(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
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

    const ARRAY_VALUE_AS_INT: u32 = 0x00db_ac90;

    const ARRAY_VALUE_AS_OBJECT: u32 = 0x00db_aca0;

    const ARRAY_VALUE_AS_REAL: u32 = 0x00db_ac80;

    const ARRAY_VALUE_AS_STRING: u32 = 0x00db_ac70;

    const ARRAY_VALUE_AS_VEC: u32 = 0x00db_ac50;

    const OBJECT_VALUE_AS_INT: u32 = 0x00db_a990;

    const OBJECT_VALUE_AS_OBJECT: u32 = 0x00db_a9d0;

    const OBJECT_VALUE_AS_REAL: u32 = 0x00db_aa00;

    const OBJECT_VALUE_AS_STRING: u32 = 0x00db_a9c0;

    const OBJECT_VALUE_AS_VEC: u32 = 0x00db_a9a0;

    #[test]
    fn copier_fill_native_simple_member_array_value() {
        Diff::new(entry!(
            0x00dc_4a80,
            hkdataobjectutil_callback::copier_fill_native_simple_member_array_value(
                Ptr<Copier>,
                u32,
                u32,
                Ptr,
                u32,
                u32,
            )
                -> u32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let accessors: &SimpleAccessors = &ARRAY_ACCESSORS;
            e.map(0x010d_6000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            install_router(e);
            install_arrays(e);
            let floats = e.mem.alloc(0x40);
            for n in 0..16 {
                e.mem.set_f32(floats + 4 * n, 1.0 + n as f32);
            }
            let text = e.mem.alloc(8);
            e.mem.set_cstr(text, b"txt");
            let value = SimpleValue {
                integer: 0xffff_ff85,
                real: 1.25,
                vector: floats,
                object: 0,
                string: text,
            };
            install_simple(e, accessors, &value);
            e.register_double(STRING_DUP, |e, a| {
                let copy = e.mem.alloc(8);
                let text = e.mem.cstr(a[0]);
                e.mem.set_cstr(copy, &text);
                ret(copy)
            });
            e.register_double(CONVERT_MATRIX_3, |_, _| Ret::default());
            e.register_double(CONVERT_MATRIX_3_B, |_, _| Ret::default());
            e.register_double(CONVERT_MATRIX_4, |_, _| Ret::default());
            let (copier, _package) = copier_block(e, 0);
            let target = e.mem.alloc(0x40);
            let value_ptr = 0x6000u32;
            args![copier, target, 1u32 - case.word(0), value_ptr, 0u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn copier_fill_native_simple_member_object_value() {
        Diff::new(entry!(
            0x00dc_4fa0,
            hkdataobjectutil_callback::copier_fill_native_simple_member_object_value(
                Ptr<Copier>,
                u32,
                u32,
                Ptr,
                u32,
                u32,
            )
                -> u32
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let accessors: &SimpleAccessors = &OBJECT_ACCESSORS;
            e.map(0x010d_6000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            install_router(e);
            install_arrays(e);
            let floats = e.mem.alloc(0x40);
            for n in 0..16 {
                e.mem.set_f32(floats + 4 * n, 1.0 + n as f32);
            }
            let text = e.mem.alloc(8);
            e.mem.set_cstr(text, b"txt");
            let value = SimpleValue {
                integer: 0xffff_ff85,
                real: 1.25,
                vector: floats,
                object: 0,
                string: text,
            };
            install_simple(e, accessors, &value);
            e.register_double(STRING_DUP, |e, a| {
                let copy = e.mem.alloc(8);
                let text = e.mem.cstr(a[0]);
                e.mem.set_cstr(copy, &text);
                ret(copy)
            });
            e.register_double(CONVERT_MATRIX_3, |_, _| Ret::default());
            e.register_double(CONVERT_MATRIX_3_B, |_, _| Ret::default());
            e.register_double(CONVERT_MATRIX_4, |_, _| Ret::default());
            let (copier, _package) = copier_block(e, 0);
            let target = e.mem.alloc(0x40);
            let value_ptr = 0x6000u32;
            args![copier, target, 1u32 - case.word(0), value_ptr, 0u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkdataobjectutil_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::data_object_utilities::hkdataobjectutil_dispatch;
    use engine_typed::havok::object_patches::HkMapBase;
    use engine_typed::havok::HAVOK;
    #[test]
    fn the_first_used_slot_is_found_from_the_start() {
        Diff::new(entry!(
            0x00dc_35e0,
            hkdataobjectutil_dispatch::the_first_used_slot_is_found_from_the_start(
                Ptr<HkMapBase>,
            )
                -> i32
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x010d_6000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            let map = e.mem.alloc(12);
            let slots = e.mem.alloc(96);
            for n in 0..8 {
                e.mem.set_u32(slots + 12 * n, 0xffff_ffff);
            }
            e.mem.set_u32(map, slots);
            e.mem.set_i32(map + 8, 7 - case.word(0) as i32);
            args![map].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkdataobjectutil_geometry {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::data_object_utilities::hkdataobjectutil_geometry;
    use engine_typed::havok::data_object_utilities::Copier;
    #[test]
    fn copier_find_or_copy() {
        Diff::new(entry!(
            0x00dc_4430,
            hkdataobjectutil_geometry::copier_find_or_copy(Ptr<Copier>, Ptr, Ptr, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let handle = e.mem.alloc(8);
            let object = e.mem.alloc(16);
            e.mem.set_u32(handle, object);
            let out = e.mem.alloc(8);
            e.mem.set_u64(out, u64::MAX);
            let copier = e.mem.alloc(0x100);
            let flag = 1u32 - case.word(0);
            e.register_double(0x00db_a850, |e, a| {
                e.mem.set_u32(a[1], 0);
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });
            args![copier, out, handle, flag].to_vec()
        })
        .goes_by_address(&[0x00db_a980, 0x00db_a850, 0x00db_a670, 0x00db_a660])
        .run()
        .assert_same();
    }
}
mod hkdataobjectutil_link {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::data_object_utilities::hkdataobjectutil_link;
    use engine_typed::havok::object_patches::HkMapBase;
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
    fn the_large_map_holds_two_value_words() {
        Diff::new(entry!(
            0x00dc_3740,
            hkdataobjectutil_link::the_large_map_holds_two_value_words(
                Ptr<HkMapBase>,
                Ptr,
                u32,
                u32,
                u32,
                u32,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x010d_6000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            let (_, blocks) = install_router(e);
            let map = new_map(e);
            args![map, blocks, 0x100u32, 1u32, 0xaau32 + case.word(0), 0xbbu32].to_vec()
        })
        .goes_by_address(&[0x00dc_39b0])
        .run()
        .assert_same();
    }
}
mod hkdataobjectutil_query {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::data_object_utilities::hkdataobjectutil_query;
    use engine_typed::havok::object_patches::HkMapBase;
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
    fn the_small_map_inserts_looks_up_clears_and_resizes() {
        Diff::new(entry!(
            0x00dc_38f0,
            hkdataobjectutil_query::the_small_map_inserts_looks_up_clears_and_resizes(
                Ptr<HkMapBase>,
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x010d_6000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            let (_, blocks) = install_router(e);
            let map = new_map(e);

            e.call(0x00dc_3600, &args![map, blocks, 0x100u32, 1u32, 11u32]);

            let _get = |e: &mut Engine, high: u32, default: u32| {
                e.call(0x00dc_36b0, &args![map, 0x100u32, high, default])
                    .u32()
            };

            e.call(0x00dc_3600, &args![map, blocks, 0x100u32, 1u32, 12u32]);

            for high in 2..=5u32 {
                e.call(
                    0x00dc_3600,
                    &args![map, blocks, 0x100u32, high, high * 10 + case.word(0)],
                );
            }

            for _high in 2..=5u32 {}

            let _table = e.mem.u32(map);
            args![map].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkdataobjectutil_traversal {
    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::data_object_utilities::hkdataobjectutil_traversal;
    use engine_typed::havok::data_object_utilities::Cloner;
    #[test]
    fn cloner_copy_simple_value_array_value() {
        Diff::new(entry!(
            0x00dc_37f0,
            hkdataobjectutil_traversal::cloner_copy_simple_value_array_value(
                Ptr<Cloner>,
                u32,
                u32,
                Ptr,
            )
        ))
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let cloner = e.mem.alloc(0x20);
            let destination = e.mem.alloc(12);
            let source = e.mem.alloc(8);
            e.mem.set_u32(source, 2);
            e.mem.set_u32(source + 4, (-3i32) as u32);
            e.register_double(0x00db_ac40, |e, a| Ret {
                eax: e.mem.u32(a[0]),
                ..Ret::default()
            });
            e.register_double(0x00db_ac90, |e, a| Ret {
                eax: e.mem.u32(a[0] + 4),
                ..Ret::default()
            });
            e.register_double(0x00db_ada0, |e, a| {
                let at = e.mem.u32(a[0]) + 4 * e.mem.u32(a[0] + 4);
                e.mem.set_u32(at, a[1]);
                Ret::default()
            });
            args![cloner, destination, 1u32 - case.word(0), source].to_vec()
        })
        .run()
        .assert_same();
    }
}
