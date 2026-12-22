//! Differential fixtures for Havok packfiles, agents and constraint rows.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
trait FloatDiff {
    fn havok_float(self) -> Self;
}
impl FloatDiff for engine_core::typed::diff::Diff {
    fn havok_float(self) -> Self {
        self.family(&engine_typed::havok::HAVOK)
            .control_words(ROUNDING_BY_THREAD)
            .allow_nan_payloads()
            .max_calls(2000)
    }
}

mod hkpackfilewriter_agent {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::packfile_agents::hkpackfilewriter_agent;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CLASS_GET_NAME: u32 = 0x00d4_6d40;

    const CLASS_GET_PARENT: u32 = 0x00d4_6d50;

    const CLASS_GET_SIGNATURE: u32 = 0x00d4_7690;

    const CLASS_HAS_VTABLE: u32 = 0x00d4_70f0;

    const MAP_FIND_KEY: u32 = 0x00cb_18f0;

    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1930;

    const MAP_INSERT: u32 = 0x00cb_1870;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const NAME_HK_CLASS: u32 = 0x010d_66fc;

    const NAME_HK_CLASS_ENUM: u32 = 0x010d_6640;

    const STRING_COMPARE: u32 = 0x00cb_0fa0;

    const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;

    const STRING_MAP_INSERT: u32 = 0x00d8_74d0;

    const STRING_MAP_LOOKUP: u32 = 0x00d8_7650;

    pub(super) fn class(e: &mut Engine, name: &str, parent: u32, signature: u32) -> u32 {
        let name = string(e, name);
        let at = e.mem.alloc(0x10);
        e.mem.set_u32(at, name);
        e.mem.set_u32(at + 4, parent);
        e.mem.set_u32(at + 8, signature);
        at
    }

    pub(super) fn install_allocator(e: &mut Engine) -> u32 {
        e.register_double(FREE_BLOCK_DOUBLE, |_, _| Ret::default());
        e.register_double(FREE_DATA_DOUBLE, |_, _| Ret::default());
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(table + 8, FREE_BLOCK_DOUBLE);
        e.mem.set_u32(table + 0x10, FREE_DATA_DOUBLE);
        let allocator = e.mem.alloc(0x10);
        e.mem.set_u32(allocator, table);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        allocator
    }

    pub(super) fn install_classes(e: &mut Engine) {
        e.register_double(CLASS_GET_NAME, |e, a| Ret {
            eax: e.mem.u32(a[0]),
            ..Ret::default()
        });
        e.register_double(CLASS_GET_PARENT, |e, a| Ret {
            eax: e.mem.u32(a[0] + 4),
            ..Ret::default()
        });
        e.register_double(CLASS_GET_SIGNATURE, |e, a| Ret {
            eax: e.mem.u32(a[0] + 8),
            ..Ret::default()
        });
        e.register_double(CLASS_HAS_VTABLE, |e, a| {
            e.mem.set_u8(a[1], (a[0] & 1) as u8);
            Ret {
                eax: a[1],
                ..Ret::default()
            }
        });
        e.register_double(STRING_COMPARE, |e, a| {
            let (left, right) = (e.mem.cstr(a[0]), e.mem.cstr(a[1]));
            Ret {
                eax: match left.cmp(&right) {
                    std::cmp::Ordering::Less => 0xffff_ffff,
                    std::cmp::Ordering::Equal => 0,
                    std::cmp::Ordering::Greater => 1,
                },
                ..Ret::default()
            }
        });
        e.mem.set_cstr(NAME_HK_CLASS, b"hkClass");
        e.mem.set_cstr(NAME_HK_CLASS_ENUM, b"hkClassEnum");
    }

    pub(super) fn install_maps(e: &mut Engine) -> Store {
        let store: Store = Rc::default();
        let inserts = Rc::clone(&store);
        e.register_double(MAP_INSERT, move |_, a| {
            inserts.borrow_mut().insert((a[0], a[2]), a[3]);
            Ret::default()
        });
        let gets = Rc::clone(&store);
        e.register_double(MAP_GET_WITH_DEFAULT, move |_, a| Ret {
            eax: gets.borrow().get(&(a[0], a[1])).copied().unwrap_or(a[2]),
            ..Ret::default()
        });
        let finds = Rc::clone(&store);
        e.register_double(MAP_FIND_KEY, move |e, a| {
            let present = finds.borrow().contains_key(&(a[0], a[1]));
            Ret {
                eax: if present { 0 } else { e.mem.u32(a[0] + 8) + 1 },
                ..Ret::default()
            }
        });
        let string_inserts = Rc::clone(&store);
        e.register_double(STRING_MAP_INSERT, move |_, a| {
            string_inserts.borrow_mut().insert((a[0], a[1]), a[2]);
            Ret::default()
        });
        let string_gets = Rc::clone(&store);
        e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| Ret {
            eax: string_gets
                .borrow()
                .get(&(a[0], a[1]))
                .copied()
                .unwrap_or(a[2]),
            ..Ret::default()
        });
        let lookups = Rc::clone(&store);
        e.register_double(STRING_MAP_LOOKUP, move |e, a| {
            let value = lookups.borrow().get(&(a[0], a[1])).copied();
            if let Some(value) = value {
                e.mem.set_u32(a[2], value);
            }
            Ret {
                eax: u32::from(value.is_none()),
                ..Ret::default()
            }
        });
        store
    }

    fn metadata_classes(e: &mut Engine) -> (u32, u32, u32) {
        let plain = class(e, "Foo", 0, 0);
        let hk_class = class(e, "hkClass", 0, 0);
        let hk_enum = class(e, "hkClassEnum", 0, 0);
        (plain, hk_class, hk_enum)
    }

    pub(super) fn writer(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0xd0);
        e.mem.set_u32(this + 0x1c, 7);
        e.mem.set_u32(this + 0xa4, 7);
        this
    }

    const FREE_BLOCK_DOUBLE: u32 = 0x0900_0012;

    const FREE_DATA_DOUBLE: u32 = 0x0900_0013;

    type Store = Rc<RefCell<std::collections::HashMap<(u32, u32), u32>>>;

    pub(super) fn string(e: &mut Engine, text: &str) -> u32 {
        let at = e.mem.alloc(text.len() as u32 + 1);
        e.mem.set_cstr(at, text.as_bytes());
        at
    }

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const CAPACITY_MASK: u32 = 0x3fff_ffff;

    pub(super) fn section_fixture(e: &mut Engine) -> (u32, Store, [u32; 3]) {
        install_allocator(e);
        install_classes(e);
        install_reserve_more(e);
        let store = install_maps(e);
        let this = writer(e);
        let root = class(e, "Root", 0, 0);
        let middle = class(e, "Middle", root, 0);
        let leaf = class(e, "Leaf", middle, 0);
        (this, store, [leaf, middle, root])
    }

    pub(super) fn install_reserve_more(e: &mut Engine) {
        e.register_double(ARRAY_RESERVE_MORE, |e, a| {
            let (array, element) = (a[1], a[2]);
            let size = e.mem.u32(array + 4);
            let capacity = (e.mem.u32(array + 8) & CAPACITY_MASK) * 2 + 2;
            let block = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for offset in 0..size * element {
                let byte = e.mem.u8(old + offset);
                e.mem.set_u8(block + offset, byte);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
    }

    const CLASS_OBJECT_C: u32 = 0x0126_cae8;

    const ERROR_REPORTER_GLOBAL: u32 = 0x0126_8360;

    const OFFSET_STREAM_WRITER_CONSTRUCT: u32 = 0x00e0_2ef0;

    const PLATFORM_WRITER_CONSTRUCT: u32 = 0x00e0_2bb0;

    const PLATFORM_WRITER_DESTRUCT: u32 = 0x00e0_2c70;

    const PLATFORM_WRITE_OBJECT: u32 = 0x00e0_2a80;

    const RELOCATION_INFO_CONSTRUCT: u32 = 0x00db_d870;

    const RELOCATION_INFO_DESTRUCT: u32 = 0x00e0_28e0;

    const STRUCTURE_LAYOUT_CONSTRUCT: u32 = 0x00dc_1670;

    const TEXT_BUILDER_APPEND: u32 = 0x00cc_01c0;

    const TEXT_BUILDER_CONSTRUCT: u32 = 0x00cb_1600;

    const TEXT_BUILDER_DESTRUCT: u32 = 0x00cc_00e0;

    const TYPES_TAG_POINTER: u32 = 0x011b_7aec;

    fn add_object_writer(e: &mut Engine, store: &Store) -> u32 {
        let this = writer(e);
        store
            .borrow_mut()
            .insert((this + 0x14, CLASS_OBJECT_C), 0xffff_ffff);
        this
    }

    fn install_add_object(e: &mut Engine) -> (u32, Store) {
        let allocator = install_allocator(e);
        install_classes(e);
        install_reserve_more(e);
        install_reporter(e, 0);
        let store = install_maps(e);
        for address in [
            RELOCATION_INFO_CONSTRUCT,
            RELOCATION_INFO_DESTRUCT,
            STRUCTURE_LAYOUT_CONSTRUCT,
            PLATFORM_WRITER_CONSTRUCT,
            OFFSET_STREAM_WRITER_CONSTRUCT,
            PLATFORM_WRITE_OBJECT,
            PLATFORM_WRITER_DESTRUCT,
        ] {
            e.register_double(address, |_, _| Ret::default());
        }

        let name = string(e, "ClassObject");
        e.mem.set_u32(CLASS_OBJECT_C, name);
        e.mem.set_u32(TYPES_TAG_POINTER, 0x7777);
        (allocator, store)
    }

    fn install_reporter(e: &mut Engine, result: u32) {
        e.register_double(REPORT_DOUBLE, move |_, _| Ret {
            eax: result,
            ..Ret::default()
        });
        let table = e.mem.alloc(0x20);
        e.mem.set_u32(table + 0xc, REPORT_DOUBLE);
        let reporter = e.mem.alloc(0x10);
        e.mem.set_u32(reporter, table);
        e.mem.set_u32(ERROR_REPORTER_GLOBAL, reporter);
        e.register_double(TEXT_BUILDER_CONSTRUCT, |_, _| Ret::default());
        e.register_double(TEXT_BUILDER_APPEND, |_, a| Ret {
            eax: a[0],
            ..Ret::default()
        });
        e.register_double(TEXT_BUILDER_DESTRUCT, |_, _| Ret::default());
    }

    const REPORT_DOUBLE: u32 = 0x0900_0020;

    #[test]
    fn hkp_packfile_writer_not_duplicate_meta_data() {
        Diff::new(entry!(0x00db_db70, hkpackfilewriter_agent::hkp_packfile_writer_not_duplicate_meta_data(Ptr, u32, u32) -> u32))
            .goes_by_address(&[0x00d4_6d40, 0x00cb_0fa0, 0x00d8_74d0])
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[Input::Of(&[0, 1, 2])])
            .goes_by_address(&[0x00d8_7800])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);
                install_classes(e);
                let _store = install_maps(e);
                install_allocator(e);
                let this = writer(e);
                let classes = metadata_classes(e);
                let plain = match case.word(0) {
                    0 => classes.0,
                    1 => classes.1,
                    _ => classes.2,
                };
                let object = class(e, "Bar", 0, 0);
                args![this, object, plain].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_packfile_writer_section_tag_to_index() {
        Diff::new(entry!(0x00db_dd40, hkpackfilewriter_agent::hkp_packfile_writer_section_tag_to_index(Ptr, u32) -> u32))
            .goes_by_address(&[0x00d8_7650])
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[Input::Of(&[0, 3, 7])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);
                install_allocator(e);
                let store = install_maps(e);
                let this = writer(e);
                store
                    .borrow_mut()
                    .insert((this + 0x70, 0x900), case.word(0));
                args![this, 0x900u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_packfile_writer_add_pending_write() {
        Diff::new(entry!(
            0x00db_de40,
            hkpackfilewriter_agent::hkp_packfile_writer_add_pending_write(
                Ptr, u32, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00db_ddc0, 0x00c8_5750, 0x00c9_0940])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 8])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (this, store, [leaf, _, _]) = section_fixture(e);
            store
                .borrow_mut()
                .insert((this + 0x9c, 0x500), case.word(0));
            args![this, 0x10u32, 0x20u32, 0x500u32, leaf, 0x900u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_packfile_writer_add_object() {
        Diff::new(entry!(
            0x00db_e150,
            hkpackfilewriter_agent::hkp_packfile_writer_add_object(Ptr, u32, u32, u32, u32, u32)
        ))
        .goes_by_address(&[0x00cb_18f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let (_, store) = install_add_object(e);
            let this = add_object_writer(e, &store);
            store
                .borrow_mut()
                .insert((this + 0x14, 0x500), case.word(0));
            args![this, 0x500u32, 0x1000u32, 0u32, 0u32, 0x900u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpagent1nmachine_agent_tracks {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::packfile_agents::hkpagent1nmachine_agent_tracks;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CALC_MULTI_PENETRATION_DEPTH: u32 = 0x00df_aba0;

    const INITIAL_DOT: u32 = 0x0101_62c0;

    const LOW_DOT: u32 = 0x0102_17d8;

    const ONE: u32 = 0x0101_2070;

    const PARALLEL_DOT: u32 = 0x010c_c5d0;

    const SMALL_DEPTH: u32 = 0x0101_ffa0;

    const TOLERANCE_SCALE: u32 = 0x0103_c7c8;

    const WELD_ADDEND: u32 = 0x0101_2060;

    pub(super) fn contact(e: &mut Engine, normal: [f32; 3], distance: f32, word: u32) -> u32 {
        let at = e.mem.alloc(0x30);
        for (i, value) in normal.iter().enumerate() {
            e.mem.set_f32(at + 0x10 + 4 * i as u32, *value);
        }
        e.mem.set_f32(at + 0x1c, distance);
        e.mem.set_u32(at + 0x20, word);
        at
    }

    fn weld_setup(
        e: &mut Engine,
        records: &[(u32, u32)],
        peers: &[u32],
        handles: &[u32],
        flags: [u32; 4],
    ) -> Weld {
        comparison_constants(e);
        let (dispatcher, _) = dispatcher(e, 0x16bc, &[(1, CALLBACK_C)]);
        e.mem.set_u32(dispatcher + 0x50 + 0x16c0, CALLBACK_D);
        e.mem.set_u32(dispatcher + 0x50 + 0x16c4, CALLBACK_E);
        for (kind, flag) in flags.iter().enumerate() {
            e.mem.set_u32(dispatcher + 0x110 + 4 * kind as u32, *flag);
        }
        for function in [CALLBACK_C, CALLBACK_D, CALLBACK_E, SLOT_10, SLOT_14] {
            e.register_double(function, |_, _| Ret::default());
        }
        let limit = e.mem.alloc(4);
        e.mem.set_f32(limit, 1.3);
        let holder = e.mem.alloc(0x70);
        e.mem.set_u32(holder, dispatcher);
        e.mem.set_u32(holder + 0x60, limit);
        let world = e.mem.alloc(0x20);
        e.mem.set_f32(world + 0x10, 0.3);
        e.mem.set_u32(world + 0xc, 1);
        let ctx0 = e.mem.alloc(0x10);
        e.mem.set_u32(ctx0, world);
        e.mem.set_u32(ctx0 + 8, 0x7a7a);
        let ctx1 = e.mem.alloc(0x10);
        e.mem.set_u32(ctx1 + 8, 0x6b6b);
        let shapes: Shapes = Rc::default();
        let shape_log = Rc::clone(&shapes);
        let queue = Rc::new(RefCell::new(handles.to_vec()));
        e.register_double(SLOT_C, move |e, a| {
            let at = a[2];
            shape_log
                .borrow_mut()
                .push(std::array::from_fn(|i| e.mem.u32(at + 4 * i as u32)));
            let handle = queue.borrow_mut().remove(0);
            Ret {
                eax: 0xbeef_0000 | handle,
                ..Ret::default()
            }
        });
        let callbacks = object(e, &[(0xc, SLOT_C), (0x10, SLOT_10), (0x14, SLOT_14)]);
        let ctx = e.mem.alloc(0x40);
        e.mem.set_u32(ctx, ctx0);
        e.mem.set_u32(ctx + 4, ctx1);
        e.mem.set_u32(ctx + 0xc, holder);
        e.mem.set_u32(ctx + 0x10, callbacks);

        let mut keyed = std::collections::HashMap::new();
        let list = e.mem.alloc(0x408 + 12 * records.len() as u32 + 16);
        for (i, (contact, key)) in records.iter().enumerate() {
            let entry = e.mem.alloc(0x20);
            e.mem.set_u8(entry + 1, 1);
            e.mem.set_u32(entry + 8, *key);
            let at = list + 0x408 + 12 * i as u32;
            e.mem.set_u32(at, *contact);
            e.mem.set_u32(at + 4, entry);
            e.mem.set_u32(at + 8, 0x300 + i as u32);
            let body = e.mem.alloc(0x20);
            e.mem.set_u32(body + 0xc, 2);
            keyed.insert(*key, body);
        }
        e.register_double(WELD_BODY_SLOT, move |_, a| Ret {
            eax: keyed[&a[1]],
            ..Ret::default()
        });
        let bodies = object(e, &[(0x14, WELD_BODY_SLOT)]);
        e.mem
            .set_u32(list, list + 0x408 + 12 * records.len() as u32);
        for (i, peer) in peers.iter().enumerate() {
            e.mem.set_u32(list + 8 + 4 * i as u32, *peer);
        }
        e.mem.set_u32(list + 4, list + 8 + 4 * peers.len() as u32);
        let pool = e.mem.alloc(0x30 * 4);
        let state = e.mem.alloc(0x3100);
        e.mem.set_u32(state, pool + 0x30 * 3);
        e.mem.set_u32(state + 4, 0x5151);
        e.mem.set_u32(state + 0x3080, list);
        for word in 0..9 {
            e.mem.set_u32(pool + 0x60 + 4 * word, 0xa0a0_0000 + word);
        }
        let penetration: Penetrations = Rc::default();
        let penetration_log = Rc::clone(&penetration);
        e.register_double(CALC_MULTI_PENETRATION_DEPTH, move |e, a| {
            let words = |at: u32| vec![e.mem.u32(at), e.mem.u32(at + 4)];
            penetration_log
                .borrow_mut()
                .push((a.to_vec(), words(a[2]), words(a[5])));
            Ret::default()
        });
        Weld { ctx, state, bodies }
    }

    const CALLBACK_C: u32 = 0x0900_0201;

    const CALLBACK_D: u32 = 0x0900_0202;

    const CALLBACK_E: u32 = 0x0900_0203;

    type Penetrations = Rc<RefCell<Vec<(Vec<u32>, Vec<u32>, Vec<u32>)>>>;

    const SLOT_10: u32 = 0x0900_0211;

    const SLOT_14: u32 = 0x0900_0212;

    const SLOT_C: u32 = 0x0900_0210;

    type Shapes = Rc<RefCell<Vec<[u32; 4]>>>;

    const WELD_BODY_SLOT: u32 = 0x0900_0213;

    struct Weld {
        ctx: u32,
        state: u32,
        bodies: u32,
    }

    pub(super) fn comparison_constants(e: &mut Engine) {
        e.mem.set_f64(ONE, 1.0);
        e.mem.set_f64(PARALLEL_DOT, f64::from(0.9999f32));
        e.mem.set_f64(LOW_DOT, f64::from(0.8f32));
        e.mem.set_f64(SMALL_DEPTH, f64::from(0.1f32));
        e.mem.set_f64(TOLERANCE_SCALE, f64::from(0.05f32));
        e.mem.set_f64(WELD_ADDEND, 0.0);
        e.mem.set_f32(INITIAL_DOT, 2.0);
    }

    pub(super) fn dispatcher(e: &mut Engine, table: u32, agents: &[(u8, u32)]) -> (u32, u32) {
        let dispatcher = e.mem.alloc(0x2000);
        for &(agent, function) in agents {
            e.mem
                .set_u32(dispatcher + u32::from(agent) * 0x50 + table, function);
        }
        let input = e.mem.alloc(0x20);
        e.mem.set_u32(input, dispatcher);
        (dispatcher, input)
    }

    pub(super) fn object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for &(offset, function) in slots {
            e.mem.set_u32(vtable + offset, function);
        }
        let at = e.mem.alloc(0x30);
        e.mem.set_u32(at, vtable);
        at
    }

    #[test]
    fn hk_agent1n_machine_weld() {
        Diff::new(entry!(
            0x00da_3930,
            hkpagent1nmachine_agent_tracks::hk_agent1n_machine_weld(Ptr, Ptr, Ptr)
        ))
        .allow_nan_payloads()
        .control_words(super::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[Input::Of(&[7, 0xffff]), Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let stream = e.mem.alloc(0x10);
            e.mem.set_u32(0x0126_835c, 5);
            e.register_double(0x00fd_f044, move |_, _| Ret {
                eax: stream,
                ..Ret::default()
            });
            let first = contact(e, [0.3, -0.4, 0.7], -1.3, 0xffff);
            let second = contact(e, [-0.5, 0.2, 0.8], 0.7, 3);
            let peer = contact(e, [0.6, 0.1, -0.7], -0.9, 0xffff);
            let peers: &[u32] = if case.word(1) == 0 { &[] } else { &[peer] };
            let weld = weld_setup(
                e,
                &[(first, 0x901), (second, 0x902)],
                peers,
                &[case.word(0), 0xffff],
                [0x40000; 4],
            );

            args![weld.ctx, weld.bodies, weld.state].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpagent1nmachineprocess_agent_tracks {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::packfile_agents::hkpagent1nmachineprocess_agent_tracks;
    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const HALF: u32 = 0x0101_1588;

    const SIGN_MASK: u32 = 0x010c_4c00;

    pub(crate) const SKIP_CREATE: u32 = 0x0126_9200;

    const STATE_REORDER: u32 = 0x00d2_eb50;

    const TENTH: u32 = 0x0101_ffa0;

    pub(super) fn sector(e: &mut Engine, entries: &[(u8, u8, u8)]) -> (u32, Vec<u32>) {
        let at = e.mem.alloc(0x200);
        let mut offset = 0x10;
        let mut addresses = Vec::new();
        for &(kind, agent, size) in entries {
            let entry = at + offset;
            e.mem.set_u8(entry, kind);
            e.mem.set_u8(entry + 1, agent);
            e.mem.set_u8(entry + 3, size);
            addresses.push(entry);
            offset += u32::from(size);
        }
        e.mem.set_u32(at, offset - 0x10);
        (at, addresses)
    }

    pub(super) fn track(e: &mut Engine, sectors: &[u32]) -> u32 {
        let data = e.mem.alloc(4 * sectors.len() as u32 + 32);
        for (i, sector) in sectors.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *sector);
        }
        let at = e.mem.alloc(0x10);
        e.mem.set_u32(at, data);
        e.mem.set_u32(at + 4, sectors.len() as u32);
        e.mem.set_u32(at + 8, sectors.len() as u32 + 8);
        at
    }

    fn world(e: &mut Engine) -> World {
        install_allocator(e);
        monitor_stream(e);
        constants(e);
        let body_b = e.mem.alloc(0x20);
        let body_a = e.mem.alloc(0x20);
        e.mem.set_u32(body_b + 0xc, 2);
        e.mem.set_u32(body_a + 0xc, 3);
        e.register_double(BODY_SLOT_B, move |_, _| Ret {
            eax: body_b,
            ..Ret::default()
        });
        e.register_double(BODY_SLOT_A, move |_, _| Ret {
            eax: body_a,
            ..Ret::default()
        });
        e.register_double(STREAM_SLOT, |_, _| Ret::default());
        let flags = e.mem.alloc(8);
        e.register_double(CREATE_SLOT, move |_, _| Ret {
            eax: flags,
            ..Ret::default()
        });
        let dispatcher = e.mem.alloc(0x2000);
        let methods = dispatcher + 5 * 0x50;
        e.mem.set_u32(methods + 0x16dc, 0x0900_0128);
        e.register_double(0x0900_0128, |e, a| {
            e.mem.set_u32(a[1] + 0x20, e.mem.u32(a[0]));
            (a[1] + 0x30).into_ret()
        });
        e.mem.set_u32(methods + 0x16b8, 0x0900_0129);
        e.register_double(0x0900_0129, |_, a| (a[0] + 0x30).into_ret());
        e.mem.set_u32(methods + 0x16d8, 0x0900_012a);
        e.register_double(0x0900_012a, |_, _| Ret::default());
        let shapes = [e.mem.alloc(0x20), e.mem.alloc(0x20)];
        let motions = [e.mem.alloc(0x200), e.mem.alloc(0x200)];
        let collidables = [e.mem.alloc(0x20), e.mem.alloc(0x20)];
        for side in 0..2 {
            e.mem.set_u32(shapes[side] + 0xc, 1);
            e.mem.set_u32(collidables[side], shapes[side]);
            e.mem.set_u32(collidables[side] + 8, motions[side]);
            let sign = if side == 0 { 1.0f32 } else { -1.0f32 };
            for lane in 0..3u32 {
                e.mem.set_f32(
                    motions[side] + 0x40 + 4 * lane,
                    sign * (0.3 + 0.1 * lane as f32),
                );
                e.mem.set_f32(
                    motions[side] + 0x50 + 4 * lane,
                    sign * (0.7 - 0.2 * lane as f32),
                );
            }
            e.mem.set_f32(motions[side] + 0x5c, 1.3 + 0.2 * side as f32);
            e.mem.set_f32(motions[side] + 0x9c, 0.6 + 0.3 * side as f32);
            e.mem.set_f32(motions[side] + 0xa0, 1.7 - 0.4 * side as f32);
        }

        let holder = e.mem.alloc(0x30);
        let vtable = e.mem.alloc(0x40);
        e.mem.set_u32(vtable, CREATE_SLOT);
        e.mem.set_u32(vtable + 4, CREATE_SLOT);
        e.mem.set_u32(holder + 0xc, vtable);
        let object = e.mem.alloc(0x40);
        e.mem.set_f32(object + 0x18, 3.7);
        let collision_input = e.mem.alloc(0x100);
        e.mem.set_u32(collision_input, dispatcher);
        e.mem.set_f32(collision_input + 8, 1.3);
        e.mem.set_u32(collision_input + 0xc, holder);
        e.mem.set_f32(collision_input + 0x50, 1.1);
        e.mem.set_f32(collision_input + 0x54, 0.3);
        e.mem.set_u32(collision_input + 0x60, object);
        let input = e.mem.alloc(0x80);
        e.mem.set_u32(input, collidables[0]);
        e.mem.set_u32(input + 4, collidables[1]);
        e.mem.set_u32(input + 0xc, collision_input);
        e.mem.set_u32(input + 0x10, 0x4444);
        for word in 8..0x18 {
            e.mem.set_u32(input + 4 * word, 0x2000 + word);
        }
        for (lane, value) in [1.3f32, -0.7, 0.4, 0.6].into_iter().enumerate() {
            e.mem.set_f32(input + 0x70 + 4 * lane as u32, value);
        }
        let state = e.mem.alloc(0x3100);
        let list = e.mem.alloc(0x100);
        e.mem.set_u32(state, list);
        e.mem.set_u32(state + 4, 0x5757);
        e.mem.set_f32(state + 0x3030, 2.0);
        for (lane, value) in [1.0f32, 2.0, 3.0, 4.0].into_iter().enumerate() {
            e.mem.set_f32(state + 0x3020 + 4 * lane as u32, value);
        }
        let provider_b = make_object(e, &[(0x14, BODY_SLOT_B), (0x18, STREAM_SLOT)]);
        let provider_a = make_object(e, &[(0x14, BODY_SLOT_A)]);
        World {
            input,
            state,
            provider_b,
            provider_a,
        }
    }

    const BODY_SLOT_A: u32 = 0x0900_0111;

    const BODY_SLOT_B: u32 = 0x0900_0110;

    const CREATE_SLOT: u32 = 0x0900_0113;

    const STREAM_SLOT: u32 = 0x0900_0112;

    struct World {
        input: u32,
        state: u32,
        provider_b: u32,
        provider_a: u32,
    }

    pub(super) fn constants(e: &mut Engine) {
        for lane in 0..3 {
            e.mem.set_u32(SIGN_MASK + 4 * lane, 0x8000_0000);
        }
        e.mem.set_u32(SIGN_MASK + 12, 0);
        e.mem.set_f64(HALF, 0.5);
        e.mem.set_f64(TENTH, f64::from(0.1f32));
        e.mem.set_f32(WARP_MISMATCH_TIME, -1.0);
        e.mem.set_u32(SKIP_CREATE, 0);
    }

    fn install_allocator(e: &mut Engine) -> u32 {
        e.register_double(TAKE_DOUBLE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register_double(FREE_BLOCK_DOUBLE, |_, _| Ret::default());
        e.register_double(FREE_DATA_DOUBLE, |_, _| Ret::default());
        let allocator = make_object(
            e,
            &[
                (4, TAKE_DOUBLE),
                (8, FREE_BLOCK_DOUBLE),
                (0x10, FREE_DATA_DOUBLE),
            ],
        );
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        allocator
    }

    fn make_object(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for &(offset, function) in slots {
            e.mem.set_u32(vtable + offset, function);
        }
        let at = e.mem.alloc(0x30);
        e.mem.set_u32(at, vtable);
        at
    }

    pub(super) fn monitor_stream(e: &mut Engine) -> u32 {
        let stream = e.mem.alloc(0x100);
        e.mem.set_u32(stream + 4, stream + 0x40);
        e.mem.set_u32(stream + 0xc, stream + 0x40);
        e.mem.set_u32(MONITOR_SLOT, 5);
        e.register_double(TLS_GET_VALUE, move |_, a| {
            assert_eq!(a[0], 5);
            Ret {
                eax: stream,
                ..Ret::default()
            }
        });
        stream
    }

    const FREE_BLOCK_DOUBLE: u32 = 0x0900_0121;

    const FREE_DATA_DOUBLE: u32 = 0x0900_0122;

    const TAKE_DOUBLE: u32 = 0x0900_0120;

    pub(crate) const MONITOR_SLOT: u32 = 0x0126_835c;

    pub(crate) const TLS_GET_VALUE: u32 = 0x00fd_f044;

    pub(crate) const WARP_MISMATCH_TIME: u32 = 0x0101_2054;

    fn dispatch_track(e: &mut Engine, sectors: usize, kind: u8) -> u32 {
        let (first, _) = sector(e, &[(0, 0, 0x10)]);
        let (second, _) = sector(e, &[(1, 0, 0x10)]);
        if kind == 0 {
            return track(e, &[first, second][..sectors]);
        }
        let (block, entries) = sector(e, &[(kind, 5, 0x30), (1, 0, 0x10)]);
        let entry = entries[0];
        e.mem.set_u32(entry + 4, 7);
        e.mem.set_u32(entry + 8, 11);
        if matches!(kind, 4 | 5) {
            e.mem.set_u8(entry + 2, 1);
            e.mem.set_f32(entry + 12, 0.7);
            for (i, value) in [2.3, -3.1, 4.7, 10.3].into_iter().enumerate() {
                e.mem.set_f32(entry + 16 + 4 * i as u32, value);
            }
        } else if kind == 6 {
            let object = make_object(e, &[(0x18, 0x0900_012b)]);
            e.register_double(0x0900_012b, move |_, a| {
                assert_eq!(a[0], object);
                Ret::default()
            });
            e.mem.set_u32(entry + 16, object);
        }
        track(e, &[block])
    }
    #[test]
    fn hk_agent1n_machine_process() {
        Diff::new(entry!(
            0x00da_4aa0,
            hkpagent1nmachineprocess_agent_tracks::hk_agent1n_machine_process(
                Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00da_4920])
        .allow_nan_payloads()
        .control_words(super::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[
            Input::Of(&[1, 2]),
            Input::Of(&[0, 2, 3, 4, 5, 6]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let w = world(e);
            let walked = dispatch_track(e, case.word(0) as usize, case.word(1) as u8);
            if case.word(2) == 1 && matches!(case.word(1), 4 | 5) {
                let sector = e.mem.u32(e.mem.u32(walked));
                e.mem.set_f32(sector + 0x10 + 12, 0.2);
            }
            args![walked, w.input, w.provider_b, 0u32, w.state].to_vec()
        })
        .goes_by_address(&[0x00c8_5750, STATE_REORDER])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_agent_nm_machine_process() {
        Diff::new(entry!(
            0x00da_5b80,
            hkpagent1nmachineprocess_agent_tracks::hk_agent_nm_machine_process(
                Ptr, Ptr, Ptr, Ptr, Ptr, Ptr
            )
        ))
        .goes_by_address(&[0x00da_4920])
        .allow_nan_payloads()
        .control_words(super::ROUNDING_BY_THREAD)
        .max_calls(2000)
        .inputs(&[
            Input::Of(&[1, 2]),
            Input::Of(&[0, 2, 3, 4, 5, 6]),
            Input::Of(&[0, 1]),
        ])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            let w = world(e);
            let walked = dispatch_track(e, case.word(0) as usize, case.word(1) as u8);
            if case.word(2) == 1 && matches!(case.word(1), 4 | 5) {
                let sector = e.mem.u32(e.mem.u32(walked));
                e.mem.set_f32(sector + 0x10 + 12, 0.2);
            }
            args![walked, w.input, w.provider_b, w.provider_a, 0u32, w.state].to_vec()
        })
        .goes_by_address(&[0x00c8_5750, STATE_REORDER])
        .run()
        .assert_same();
    }
}
mod hkp1dbilateralconstraintbuildjacobian_collection {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::packfile_agents::hkp1dbilateralconstraintbuildjacobian_collection;
    const BUILD_BALL_SOCKET: u32 = 0x00d6_c970;

    type Lanes = [f32; 4];

    const X87_SQRT: u32 = 0x00ec_6040;

    pub(super) fn store(e: &mut Engine, address: u32, lanes: Lanes) {
        for (lane, value) in lanes.iter().enumerate() {
            e.mem.set_f32(address + 4 * lane as u32, *value);
        }
    }

    pub(super) fn data(e: &mut Engine, at_20: f32, at_24: f32) -> u32 {
        let first = body(e, [1.0, 0.0, 0.0], [1.0, 1.0, 1.0, 2.0]);
        let second = body(e, [0.0, 2.0, 0.0], [1.0, 1.0, 1.0, 3.0]);
        let data = e.mem.alloc(0x40);
        e.mem.set_f32(data + 0x20, at_20);
        e.mem.set_f32(data + 0x24, at_24);
        e.mem.set_u32(data + 0x30, first);
        e.mem.set_u32(data + 0x34, second);
        data
    }

    pub(super) fn body(e: &mut Engine, position: [f32; 3], mass: Lanes) -> u32 {
        let body = e.mem.alloc(0x80);
        store(e, body + 0x30, mass);
        store(e, body + 0x40, [position[0], position[1], position[2], 0.0]);
        store(e, body + 0x50, [1.0, 0.0, 0.0, 0.0]);
        store(e, body + 0x60, [0.0, 1.0, 0.0, 0.0]);
        store(e, body + 0x70, [0.0, 0.0, 1.0, 0.0]);
        body
    }

    #[test]
    fn hk_stabilized_ball_socket_constraint_build_jacobian_no_schema() {
        Diff::new(entry!(0x00dc_fc00, hkp1dbilateralconstraintbuildjacobian_collection::hk_stabilized_ball_socket_constraint_build_jacobian_no_schema(u32, u32, f32, u32, u32)))
            .allow_nan_payloads()
            .control_words(super::ROUNDING_BY_THREAD)
            .max_calls(2000)
            .inputs(&[Input::Of(&[0, 1, 4])])
            .goes_by_address(&[0x00ec_6040])
            .setup(|e, case| {
                let w: [f32; 3] = [1.3, -2.7, 16.3];
                e.map(0x0100_0000, 0x0030_0000);
                e.register_double(BUILD_BALL_SOCKET, move |e, a| {
                    for (index, offset) in [0x0cu32, 0x3c, 0x6c].into_iter().enumerate() {
                        e.mem.set_f32(a[3] + offset, w[index]);
                    }
                    Ret::default()
                });
                e.register(X87_SQRT, |_, a| {
                    let value = f64::from_bits((u64::from(a[1]) << 32) | u64::from(a[0]));
                    Ret {
                        st0: value.sqrt(),
                        ..Ret::default()
                    }
                });
                let data = data(e, 3.7, 5.3);
                let record = e.mem.alloc(0x100);
                let first = e.mem.alloc(0x10);
                let second = e.mem.alloc(0x10);
                store(e, first, [0.3, -0.7, 1.1, 0.0]);
                store(e, second, [-0.5, 4.3, 0.9, 0.0]);
                args![first, second, case.word(0) as f32 * 0.3 + 0.1, data, record].to_vec()
            })
            .goes_by_address(&[0x00d6_c970])
            .run()
            .assert_same();
    }
}
mod hkpagent1nmachine_contact {
    use super::hkpagent1nmachine_agent_tracks::dispatcher;
    use super::hkpagent1nmachine_agent_tracks::object;
    use super::hkpagent1nmachineprocess_agent_tracks::sector;
    use super::hkpagent1nmachineprocess_agent_tracks::track;
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::packfile_agents::hkpagent1nmachine_contact;
    use engine_typed::havok::HAVOK;
    use std::rc::Rc;
    const INVALIDATE_TIME_FUNCTION: u32 = 0x16d0;

    pub(crate) const WARP_MISMATCH_TIME: u32 = 0x0101_2054;

    const FUNCTION_A: u32 = 0x0900_0101;

    const WARP_TIME_FUNCTION: u32 = 0x16d4;

    const DESTROY_FUNCTION: u32 = 0x16b4;

    const UPDATE_FILTER_FUNCTION: u32 = 0x16c8;

    fn context(e: &mut Engine, slot: u32, flagged: bool, kind: u8, with_update: bool) -> Context {
        for function in [
            FUNCTION_A,
            FUNCTION_B,
            FUNCTION_C,
            BODY_SLOT,
            SECOND_BODY_SLOT,
        ] {
            e.register_double(function, |_, _| Ret::default());
        }
        let flag = e.mem.alloc(8);
        e.mem.set_u8(flag, u8::from(flagged));
        e.register_double(SLOT_FIRST, move |_, _| Ret {
            eax: flag,
            ..Ret::default()
        });
        e.register_double(BODY_SLOT, |_, _| Ret {
            eax: 0xb0d1,
            ..Ret::default()
        });
        e.register_double(SECOND_BODY_SLOT, |_, _| Ret {
            eax: 0xb0d2,
            ..Ret::default()
        });
        let dispatcher = e.mem.alloc(0x2000);
        e.mem
            .set_u32(dispatcher + 0x50 + DESTROY_FUNCTION, FUNCTION_A);
        if with_update {
            e.mem
                .set_u32(dispatcher + 0x50 + UPDATE_FILTER_FUNCTION, FUNCTION_B);
        }
        let decider = object(e, &[(slot, SLOT_FIRST)]);
        let ctx4 = e.mem.alloc(0x20);
        e.mem.set_u32(ctx4, dispatcher);
        e.mem.set_u32(ctx4 + 0xc, decider - 0xc);
        let ctx0 = e.mem.alloc(0x10);
        e.mem.set_u32(ctx0 + 8, 0x7a7a);
        let ctx1 = e.mem.alloc(0x10);
        e.mem.set_u32(ctx1 + 8, 0x6b6b);
        let ctx2 = object(e, &[(0x14, SECOND_BODY_SLOT)]);
        let ctx3 = object(e, &[(0x14, BODY_SLOT)]);
        let ctx = e.mem.alloc(0x20);
        for (offset, value) in [
            (0, ctx0),
            (4, ctx1),
            (8, ctx2),
            (0xc, ctx3),
            (0x10, ctx4),
            (0x14, 5),
            (0x18, 6),
        ] {
            e.mem.set_u32(ctx + offset, value);
        }
        let entry = e.mem.alloc(0x40);
        e.mem.set_u8(entry, kind);
        e.mem.set_u8(entry + 1, 1);
        e.mem.set_u8(entry + 3, 0x30);
        e.mem.set_u32(entry + 4, 0x4444);
        e.mem.set_u32(entry + 8, 0x8888);
        Context { ctx, entry }
    }

    const BODY_SLOT: u32 = 0x0900_0113;

    struct Context {
        ctx: u32,
        entry: u32,
    }

    const FUNCTION_B: u32 = 0x0900_0102;

    const FUNCTION_C: u32 = 0x0900_0103;

    const SECOND_BODY_SLOT: u32 = 0x0900_0114;

    const SLOT_FIRST: u32 = 0x0900_0110;

    pub(crate) const MEMORY_ROUTER: u32 = 0x00c8_5750;

    fn install_allocator(e: &mut Engine) -> u32 {
        e.register_double(TAKE_DOUBLE, |e, a| Ret {
            eax: e.mem.alloc(a[1]),
            ..Ret::default()
        });
        e.register_double(FREE_BLOCK_DOUBLE, |_, _| Ret::default());
        e.register_double(FREE_DATA_DOUBLE, |_, _| Ret::default());
        let allocator = object(
            e,
            &[
                (4, TAKE_DOUBLE),
                (8, FREE_BLOCK_DOUBLE),
                (0x10, FREE_DATA_DOUBLE),
            ],
        );
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        allocator
    }

    const FREE_BLOCK_DOUBLE: u32 = 0x0900_0121;

    const FREE_DATA_DOUBLE: u32 = 0x0900_0122;

    const TAKE_DOUBLE: u32 = 0x0900_0120;

    pub(crate) const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    pub(crate) const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    fn install_reserve(e: &mut Engine) {
        fn grow(e: &mut Engine, array: u32, capacity: u32, element: u32) {
            let size = e.mem.u32(array + 4);
            let block = e.mem.alloc(capacity * element);
            let old = e.mem.u32(array);
            for offset in 0..size * element {
                let byte = e.mem.u8(old + offset);
                e.mem.set_u8(block + offset, byte);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, capacity);
        }
        e.register_double(ARRAY_RESERVE, |e, a| {
            grow(e, a[1], a[2], a[3]);
            Ret::default()
        });
        e.register_double(ARRAY_RESERVE_MORE, |e, a| {
            let capacity = (e.mem.u32(a[1] + 8) & 0x3fff_ffff) * 2 + 4;
            grow(e, a[1], capacity, a[2]);
            Ret::default()
        });
    }

    const CALLBACK_DOUBLE: u32 = 0x0900_0130;

    fn install_visitor(e: &mut Engine, size: Option<u8>) -> Visits {
        let seen: Visits = Rc::default();
        let log = Rc::clone(&seen);
        e.register_double(CALLBACK_DOUBLE, move |e, a| {
            let words = std::array::from_fn(|i| e.mem.u32(a[0] + 4 * i as u32));
            log.borrow_mut().push((a.to_vec(), words));
            if let Some(size) = size {
                e.mem.set_u8(a[1] + 3, size);
            }
            Ret {
                eax: a[1] + u32::from(e.mem.u8(a[1] + 3)),
                ..Ret::default()
            }
        });
        seen
    }

    fn visit_input(e: &mut Engine) -> u32 {
        let at = e.mem.alloc(0x20);
        for word in 0..8 {
            e.mem.set_u32(at + 4 * word, 0x1000 + word);
        }
        at
    }

    type Visits = crate::Observations<(Vec<u32>, [u32; 8])>;

    #[test]
    fn hk_agent1n_machine_invalidate_tim() {
        Diff::new(entry!(
            0x00da_3510,
            hkpagent1nmachine_contact::hk_agent1n_machine_invalidate_tim(Ptr, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[1, 2])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            e.mem
                .set_f32(WARP_MISMATCH_TIME, f32::from_bits(0x7f80_0001));
            let (first, a) = sector(e, &[(4, 1, 0x30), (0, 0, 0x10), (2, 2, 0x20)]);
            let (second, _b) = sector(e, &[(10, 1, 0x20), (13, 1, 0x30), (1, 0, 0x10)]);
            for word in 0..8 {
                e.mem.set_u32(a[0] + 0xc + 4 * word, 0x1111_1111);
            }
            e.mem.set_u32(a[2] + 0xc, 0x2222_2222);
            let walked = track(e, &[first, second][2 - case.word(0) as usize..]);
            let (_, input) = dispatcher(e, INVALIDATE_TIME_FUNCTION, &[(1, FUNCTION_A)]);
            e.register_double(FUNCTION_A, |_, _| Ret::default());
            args![walked, input].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_agent1n_machine_warp_time() {
        Diff::new(entry!(
            0x00da_35f0,
            hkpagent1nmachine_contact::hk_agent1n_machine_warp_time(Ptr, f32, f32, Ptr)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 2, 5])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            e.mem.set_f32(WARP_MISMATCH_TIME, -1.0);
            let (first, a) = sector(
                e,
                &[(4, 1, 0x30), (12, 1, 0x30), (2, 1, 0x20), (3, 2, 0x20)],
            );
            let (second, _b) = sector(e, &[(0, 0, 0x10), (14, 1, 0x20), (1, 0, 0x10)]);
            e.mem.set_f32(a[0] + 0xc, 2.0);
            e.mem.set_f32(a[1] + 0xc, 3.0);
            let walked = track(e, &[first, second]);
            let (_, input) = dispatcher(e, WARP_TIME_FUNCTION, &[(1, FUNCTION_A)]);
            e.register_double(FUNCTION_A, |_, _| Ret::default());
            args![walked, 2.0f32, case.word(0) as f32, input].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn destroys_the_agent_when_the_flag_is_clear() {
        Diff::new(entry!(0x00da_3f90, hkpagent1nmachine_contact::destroys_the_agent_when_the_flag_is_clear(Ptr, Ptr, u32) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);
                e.map(0x0126_8000, 0x1000);
                let c = context(e, 4, case.word(0) != 0, 2, true);
                args![c.ctx, c.entry, 0x1234u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn destroys_the_agent_when_the_flag_is_clear_ov2() {
        Diff::new(entry!(0x00da_40e0, hkpagent1nmachine_contact::destroys_the_agent_when_the_flag_is_clear_ov2(Ptr, Ptr, u32) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);
                e.map(0x0126_8000, 0x1000);
                let c = context(e, 0, case.word(0) != 0, 2, true);
                args![c.ctx, c.entry, 0x1234u32].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk_agent1n_machine_destroy() {
        Diff::new(entry!(
            0x00da_42b0,
            hkpagent1nmachine_contact::hk_agent1n_machine_destroy(Ptr, Ptr, u32, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 11])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            let _allocator = install_allocator(e);
            let (first, _a) = sector(e, &[(4, 1, 0x30), (0, 0, 0x10), (2, 1, 0x20)]);
            let (second, _b) = sector(e, &[(13, 1, 0x30), (0, 0, 0x10), (1, 0, 0x10)]);
            let walked = track(e, &[first, second]);
            let _data = e.mem.u32(walked);
            let (dispatcher, _) = dispatcher(e, DESTROY_FUNCTION, &[(1, FUNCTION_A)]);
            e.register_double(FUNCTION_A, |_, _| Ret::default());
            args![walked, dispatcher, case.word(0), 22u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn makes_a_track_with_one_end_sector() {
        Diff::new(entry!(
            0x00da_4430,
            hkpagent1nmachine_contact::makes_a_track_with_one_end_sector(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0x8000_0000, 0x8000_0001])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            let _allocator = install_allocator(e);
            install_reserve(e);
            let walked = e.mem.alloc(0x10);
            e.mem.set_u32(walked + 4, 9);
            e.mem.set_u32(walked + 8, case.word(0));
            args![walked].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_agent1n_machine_visit_all_agents() {
        Diff::new(entry!(
            0x00da_44d0,
            hkpagent1nmachine_contact::hk_agent1n_machine_visit_all_agents(Ptr, Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            let _allocator = install_allocator(e);
            let _seen = install_visitor(e, (case.word(0) != 0).then_some(0x20));
            let input = visit_input(e);
            let (first, _) = sector(
                e,
                &[
                    (2, 1, 0x20),
                    (7, 0, 0x10),
                    (0, 0, 0x10),
                    (5, 1, 0x30),
                    (1, 0, 0x10),
                ],
            );
            let walked = track(e, &[first]);
            args![walked, input, CALLBACK_DOUBLE].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkp1dbilateralconstraintbuildjacobian_dispatch {
    use super::hkp1dbilateralconstraintbuildjacobian_collection::data;
    use super::hkp1dbilateralconstraintbuildjacobian_collection::store;
    use super::FloatDiff as _;
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::packfile_agents::hkp1dbilateralconstraintbuildjacobian_dispatch;
    const HEADER_ADDEND: u32 = 0x010c_9300;

    const NEGATION_MASK: u32 = 0x010c_44d0;

    const AXES: u32 = 0x0126_8370;

    type Lanes = [f32; 4];

    const ONES: u32 = 0x010e_c7f0;

    pub(super) fn atoms(e: &mut Engine, rows: [Lanes; 3]) -> u32 {
        let atoms = e.mem.alloc(0x40);
        for (i, row) in rows.iter().enumerate() {
            store(e, atoms + 0x10 * i as u32, *row);
        }
        atoms
    }

    pub(super) fn cursor(e: &mut Engine) -> (u32, u32) {
        let buffer = e.mem.alloc(0x100);
        let cursor = e.mem.alloc(4);
        e.mem.set_u32(cursor, buffer);
        (cursor, buffer)
    }

    #[test]
    fn the_one_row_angular_record_negates_the_axis_for_the_second_body() {
        Diff::new(entry!(0x00dc_ee80, hkp1dbilateralconstraintbuildjacobian_dispatch::the_one_row_angular_record_negates_the_axis_for_the_second_body(u32, u32, u32))).havok_float()
            .inputs(&[Input::Of(&[0, 3, 6])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.set_global(HEADER_ADDEND, 1.0 / 8_388_608.0f64);
                for lane in 0..4 {
                    e.mem.set_u32(NEGATION_MASK + 4 * lane, 0x8000_0000);
                }
                let info = e.mem.alloc(0x80);
                let mut bodies = [0u32; 2];
                for (bi, body) in bodies.iter_mut().enumerate() {
                    *body = e.mem.alloc(0x100);
                    let m = if bi == 0 { 1.3f32 } else { 2.7f32 };
                    for (row, lanes) in [
                        (0x50u32, [1.0f32, 0.0, 0.0, 0.0]),
                        (0x60, [0.0, 1.0, 0.0, 0.0]),
                        (0x70, [0.0, 0.0, 1.0, 0.0]),
                        (0x30, [m, m + 0.4, m + 0.9, 0.0]),
                    ] {
                        for (lane, value) in lanes.into_iter().enumerate() {
                            e.mem.set_f32(*body + row + 4 * lane as u32, value);
                        }
                    }
                }
                e.mem.set_u32(info + 0x30, bodies[0]);
                e.mem.set_u32(info + 0x34, bodies[1]);
                let records = e.mem.alloc(0x100);

                e.mem.set_f32(info + 0x20, 0.3);
                e.mem.set_f32(info + 0x24, case.word(0) as f32 * 0.7 + 1.1);
                let block = e.mem.alloc(0x40);
                for (lane, value) in [0.3f32, -0.4, 0.9, 0.0].into_iter().enumerate() {
                    e.mem.set_f32(block + 0x10 + 4 * lane as u32, value);
                }
                for (offset, value) in [
                    (0u32, 2.3f32),
                    (4, -3.1),
                    (8, 4.7),
                    (0x20, 5.1),
                    (0x24, 6.7),
                    (0x28, -7.3),
                ] {
                    e.mem.set_f32(block + offset, value);
                }
                let cursor = e.mem.alloc(8);
                e.mem.set_u32(cursor, records);
                args![block, info, cursor].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk1d_linear_bilateral_constraint_build_jacobian() {
        Diff::new(entry!(0x00dc_f280, hkp1dbilateralconstraintbuildjacobian_dispatch::hk1d_linear_bilateral_constraint_build_jacobian(u32, u32, u32))).havok_float()
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(|e, case| {
                e.map(HEADER_ADDEND, 8);
                e.mem.set_f64(HEADER_ADDEND, 1.0 / 8_388_608.0);
                e.map(ONES, 16);
                store(e, ONES, [1.0; 4]);
                e.map(AXES, 48);
                store(e, AXES, [1.0, 0.0, 0.0, 0.0]);
                store(e, AXES + 0x10, [0.0, 1.0, 0.0, 0.0]);
                store(e, AXES + 0x20, [0.0, 0.0, 1.0, 0.0]);

                let (cursor, _buffer) = cursor(e);
                let data = data(e, 0.7, 4.3);
                let atoms = atoms(
                    e,
                    [
                        [0.3, -0.4, 0.5, 0.0],
                        [0.2, 0.7, case.word(0) as f32 * 0.9 + 0.1, 0.0],
                        [0.3, -0.4, 0.9, 0.0],
                    ],
                );
                args![atoms, data, cursor].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpackfiledata_dispatch {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::packfile_agents::hkpackfiledata_dispatch;
    use engine_typed::havok::HAVOK;
    const MAP_CLEAR: u32 = 0x00cb_1a60;

    const STRING_MAP_CLEAR: u32 = 0x00d8_7760;

    const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;

    fn destructor_fixture(e: &mut Engine) -> u32 {
        e.register_double(DESTRUCTOR_DOUBLE, |_, _| Ret::default());
        e.register_double(MAP_CLEAR, |_, _| Ret::default());
        e.register_double(STRING_MAP_CLEAR, |_, _| Ret::default());
        let with = e.mem.alloc(0x10);
        e.mem.set_u32(with + 8, DESTRUCTOR_DOUBLE);
        let without = e.mem.alloc(0x10);
        e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |_, a| Ret {
            eax: match a[1] {
                0x202 => with,
                0x205 => without,
                _ => 0,
            },
            ..Ret::default()
        });
        let entries = e.mem.alloc(0x40);
        for index in 0..8u32 {
            let used = [2, 3, 5].contains(&index);
            e.mem.set_u32(
                entries + 8 * index,
                if used { 0x100 + index } else { 0xffff_ffff },
            );
            e.mem.set_u32(entries + 8 * index + 4, 0x200 + index);
        }
        let data = e.mem.alloc(0x70);
        e.mem.set_u32(data + 8, 0x4000);
        e.mem.set_u32(data + 0x10, entries);
        e.mem.set_u32(data + 0x14, 3);
        e.mem.set_u32(data + 0x18, 7);
        e.mem.set_u32(data + 0x20, 2);
        e.mem.set_u32(data + 0x30, 1);
        data
    }

    const DESTRUCTOR_DOUBLE: u32 = 0x0900_0070;

    #[test]
    fn hkp_packfile_data_call_destructors() {
        Diff::new(entry!(
            0x00e0_5370,
            hkpackfiledata_dispatch::hkp_packfile_data_call_destructors(Ptr)
        ))
        .goes_by_address(&[0x00d8_7760])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .goes_by_address(&[0x00d8_7800])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x0126_8000, 0x1000);

            let data = destructor_fixture(e);
            e.mem.set_u32(data + 0x30, case.word(0));
            args![data].to_vec()
        })
        .goes_by_address(&[0x00cb_1a60])
        .run()
        .assert_same();
    }

    #[test]
    fn finds_the_first_used_entry() {
        Diff::new(
            entry!(0x00e0_5950, hkpackfiledata_dispatch::finds_the_first_used_entry(Ptr) -> i32),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x0126_8000, 0x1000);

            let entries = e.mem.alloc(0x20);
            for index in 0..4u32 {
                let key = if index == case.word(0) {
                    7
                } else {
                    0xffff_ffff
                };
                e.mem.set_u32(entries + 8 * index, key);
            }
            let map = e.mem.alloc(0x10);
            e.mem.set_u32(map, entries);
            e.mem.set_u32(map + 8, 3);
            args![map].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpackfilewriter_dispatch {
    use super::hkpackfilewriter_agent::install_allocator;
    use super::hkpackfilewriter_agent::install_classes;
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::packfile_agents::hkpackfilewriter_dispatch;

    const REGISTRY_DOUBLE: u32 = 0x0900_0021;

    const EASY_FREE: u32 = 0x00c8_56c0;

    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;

    const NO_EFFECT: u32 = 0x00a2_9680;

    const STRING_MAP_DESTRUCT: u32 = 0x00d8_77d0;

    fn destroy_fixture(e: &mut Engine) -> u32 {
        let this = e.mem.alloc(0xd0);
        let names = e.mem.alloc(8);
        e.mem.set_u32(names, 0x91);
        e.mem.set_u32(names + 4, 0x92);
        e.mem.set_u32(this + 0x64, names);
        e.mem.set_u32(this + 0x68, 2);
        e.mem.set_u32(this + 0x6c, 3);
        e.mem.set_u32(this + 8, 0x7000);
        e.mem.set_u32(this + 0xc, 2);
        e.mem.set_u32(this + 0x10, 5);
        e.mem.set_u32(this + 0x80, 0x7100);
        e.mem.set_u32(this + 0x84, 1);
        e.mem.set_u32(this + 0x88, 0x8000_0002);
        e.mem.set_u32(this + 0xb8, 0x7200);
        e.mem.set_u32(this + 0xbc, 1);
        e.mem.set_u32(this + 0xc0, 4);
        this
    }

    #[test]
    fn get_exact_class() {
        Diff::new(
            entry!(0x00db_d9f0, hkpackfilewriter_dispatch::get_exact_class(u32, u32, u32) -> u32),
        )
        .goes_by_address(&[0x00d4_70f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_classes(e);
            e.register_double(REGISTRY_DOUBLE, |_, a| Ret {
                eax: a[1] + 0x10,
                ..Ret::default()
            });
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(table + 0x10, REGISTRY_DOUBLE);
            let registry = e.mem.alloc(0x10);
            e.mem.set_u32(registry, table);
            args![
                0x1000u32,
                if case.word(0) == 0 { 0u32 } else { registry },
                0x77u32
            ]
            .to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn destruct_tears_down_every_member_in_order() {
        Diff::new(entry!(
            0x00db_df60,
            hkpackfilewriter_dispatch::destruct_tears_down_every_member_in_order(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c8_56c0, 0x00d8_77d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .goes_by_address(&[0x00cb_1a90, 0x00a2_9680])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _allocator = install_allocator(e);
            for address in [
                EASY_FREE,
                MAP_CLEAR_AND_DEALLOCATE,
                NO_EFFECT,
                STRING_MAP_DESTRUCT,
            ] {
                e.register_double(address, |_, _| Ret::default());
            }
            let this = destroy_fixture(e);
            e.mem.set_u32(this + 0x68, case.word(0));
            let _names = e.mem.u32(this + 0x64);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpagent1nmachineprocess_dispatch {
    use super::hkpagent1nmachineprocess_agent_tracks::constants;
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::packfile_agents::hkpagent1nmachineprocess_dispatch;

    const TRANSFORM_SET_INVERSE: u32 = 0x00cb_21e0;

    const SWEPT_LERP2: u32 = 0x00cf_1510;

    const TRANSFORM_SET_MUL_INVERSE_MUL: u32 = 0x00cb_22f0;

    #[test]
    fn hk_agent1n_machine_flip_input() {
        Diff::new(entry!(
            0x00da_4920,
            hkpagent1nmachineprocess_dispatch::hk_agent1n_machine_flip_input(Ptr, Ptr)
        ))
        .goes_by_address(&[0x00cb_21e0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 0x11])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            constants(e);
            e.register_double(TRANSFORM_SET_INVERSE, |_, _| Ret::default());
            let source = e.mem.alloc(0x100);
            let destination = e.mem.alloc(0x100);
            e.mem.set_u32(source, case.word(0));
            e.mem.set_u32(source + 4, 0x22);
            e.mem.set_u32(source + 0xc, 0x33);
            e.mem.set_u32(source + 0x10, 0x44);
            for (lane, value) in [1.0f32, -2.0, 0.5, 8.0].into_iter().enumerate() {
                e.mem.set_f32(source + 0x70 + 4 * lane as u32, value);
            }
            args![destination, source].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_agent1n_machine_init_input_at_time() {
        Diff::new(entry!(
            0x00da_49b0,
            hkpagent1nmachineprocess_dispatch::hk_agent1n_machine_init_input_at_time(Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00cb_22f0, 0x00cf_1510])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 0x1234])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);
            e.map(0x0126_8000, 0x1000);

            e.register_double(SWEPT_LERP2, |_, _| Ret::default());
            e.register_double(TRANSFORM_SET_MUL_INVERSE_MUL, |_, _| Ret::default());
            let motions = [e.mem.alloc(0x100), e.mem.alloc(0x100)];
            let bodies = [e.mem.alloc(0x20), e.mem.alloc(0x20)];
            e.mem.set_u32(bodies[0], 0xaaaa);
            e.mem.set_u32(bodies[0] + 4, 0xbbbb);
            e.mem.set_u32(bodies[0] + 8, motions[0]);
            e.mem.set_u32(bodies[1] + 8, motions[1]);
            let collision_input = e.mem.alloc(0x100);

            e.mem.set_u32(collision_input + 0x50, 0x7f80_0001);
            let source = e.mem.alloc(0x40);
            e.mem.set_u32(source, bodies[0]);
            e.mem.set_u32(source + 4, bodies[1]);
            e.mem.set_u32(source + 0xc, collision_input);
            e.mem.set_u32(source + 0x10, case.word(0));
            let block = e.mem.alloc(0x80);
            let output = e.mem.alloc(0x40);
            args![source, block, output].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkp1dbilateralconstraintbuildjacobian_group {
    use super::hkp1dbilateralconstraintbuildjacobian_collection::data;
    use super::hkp1dbilateralconstraintbuildjacobian_collection::store;
    use super::hkp1dbilateralconstraintbuildjacobian_dispatch::atoms;
    use super::hkp1dbilateralconstraintbuildjacobian_dispatch::cursor;
    use super::FloatDiff as _;
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::packfile_agents::hkp1dbilateralconstraintbuildjacobian_group;
    const AXES: u32 = 0x0126_8370;

    const HEADER_ADDEND: u32 = 0x010c_9300;

    const ONES: u32 = 0x010e_c7f0;

    #[test]
    fn hk1d_linear_friction_build_jacobian() {
        Diff::new(entry!(
            0x00dc_f100,
            hkp1dbilateralconstraintbuildjacobian_group::hk1d_linear_friction_build_jacobian(
                u32, u32, u32
            )
        ))
        .havok_float()
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, case| {
            e.map(HEADER_ADDEND, 8);
            e.mem.set_f64(HEADER_ADDEND, 1.0 / 8_388_608.0);
            e.map(ONES, 16);
            store(e, ONES, [1.0; 4]);
            e.map(AXES, 48);
            store(e, AXES, [1.0, 0.0, 0.0, 0.0]);
            store(e, AXES + 0x10, [0.0, 1.0, 0.0, 0.0]);
            store(e, AXES + 0x20, [0.0, 0.0, 1.0, 0.0]);

            let (cursor, _buffer) = cursor(e);
            let data = data(e, 0.7, 4.3);
            e.mem.set_f32(data + 4, 6.1);
            let atoms = atoms(e, [[0.3, -0.4, 0.5, 0.0], [0.2, -0.3, 1.1, 0.0], [0.0; 4]]);

            let pointed = e.mem.alloc(0x10);
            e.mem.set_f32(pointed + 4, 3.3);
            e.mem.set_f32(atoms + 0x20, case.word(0) as f32 * 0.7 + 0.3);
            e.mem.set_u32(atoms + 0x24, pointed);
            args![atoms, data, cursor].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpackfilewriter_link {
    use super::hkpackfilewriter_agent::install_allocator;
    use super::hkpackfilewriter_agent::install_classes;
    use super::hkpackfilewriter_agent::install_maps;
    use super::hkpackfilewriter_agent::section_fixture;
    use super::hkpackfilewriter_agent::writer;
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::packfile_agents::hkpackfilewriter_link;

    const DATA_TAG_POINTER: u32 = 0x011b_7ae8;

    const SOURCE_OBJECT_GLOBAL: u32 = 0x0126_8b08;

    const REGISTRY_DOUBLE: u32 = 0x0900_0021;

    const SOURCE_DOUBLE: u32 = 0x0900_0022;

    #[test]
    fn hkp_packfile_writer_find_section_for() {
        Diff::new(entry!(0x00db_ddc0, hkpackfilewriter_link::hkp_packfile_writer_find_section_for(Ptr, u32, u32, u32) -> u32))
            .goes_by_address(&[0x00d4_6d40, 0x00d8_7800, 0x00d4_6d50])
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[Input::Of(&[0, 0x900])])
            .goes_by_address(&[0x00db_dd40])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);
                let (this, _store, [leaf, _, root]) = section_fixture(e);
                let tag = e.mem.u32(if case.word(0) == 0 { leaf } else { root });
                e.register_double(0x00c8_5690, |e, a| Ret { eax: e.mem.alloc(a[1]), ..Ret::default() });
                args![this, 0x500u32, leaf, tag].to_vec()
            })
            .goes_by_address(&[0x00cb_1930])
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_packfile_writer_set_contents_with_registry() {
        Diff::new(entry!(
            0x00db_e680,
            hkpackfilewriter_link::hkp_packfile_writer_set_contents_with_registry(
                Ptr, u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00d4_70f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 3])])
        .goes_by_address(&[0x00db_e150])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            install_allocator(e);
            install_classes(e);
            let store = install_maps(e);

            let registry_table = e.mem.alloc(0x20);
            e.mem.set_u32(registry_table + 0x10, REGISTRY_DOUBLE);
            let registry = e.mem.alloc(0x10);
            e.mem.set_u32(registry, registry_table);
            e.register_double(REGISTRY_DOUBLE, |_, _| Ret {
                eax: 0x2000,
                ..Ret::default()
            });
            e.register_double(SOURCE_DOUBLE, move |_, _| Ret {
                eax: registry,
                ..Ret::default()
            });
            let source_table = e.mem.alloc(0x20);
            e.mem.set_u32(source_table + 0x14, SOURCE_DOUBLE);
            let source = e.mem.alloc(0x10);
            e.mem.set_u32(source, source_table);
            e.mem.set_u32(SOURCE_OBJECT_GLOBAL, source);
            let this = writer(e);
            e.mem.set_u32(DATA_TAG_POINTER, 0x1234);

            store
                .borrow_mut()
                .insert((this + 0x14, 0x500), case.word(0));
            store.borrow_mut().insert((this + 0x14, 0x2000), 4);
            args![this, 0x500u32, 0x1001u32, 0u32, 0u32].to_vec()
        })
        .goes_by_address(&[0x00cb_1930])
        .run()
        .assert_same();
    }
}
mod hkpagent1nmachine_link {
    use super::hkpagent1nmachine_agent_tracks::comparison_constants;
    use super::hkpagent1nmachine_agent_tracks::contact;
    use super::FloatDiff as _;
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::packfile_agents::hkpagent1nmachine_link;

    fn relation(e: &mut Engine, this: u32, other: u32) -> u32 {
        let limit = e.mem.alloc(4);
        e.mem.set_f32(limit, 1.0);
        e.call(0x00da_37d0, &args![this, other, 1.0f32, limit, 0.0f32])
            .u32()
    }

    #[test]
    fn contact_comparison_returns_two_for_a_conflict() {
        Diff::new(entry!(0x00da_37d0, hkpagent1nmachine_link::contact_comparison_returns_two_for_a_conflict(Ptr, Ptr, f32, Ptr, f32) -> u32)).havok_float()
            .inputs(&[Input::Of(&[0, 4, 8]), Input::Of(&[0xffff, 3])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);
                e.map(0x0126_8000, 0x1000);

                comparison_constants(e);
                let this = contact(e, [0.0, 0.0, 1.0], -5.0, 0xffff);
                let other = contact(e, [1.0, 0.0, 0.0], -5.0, 3);
                assert_eq!(relation(e, this, other), 2);

                e.mem.set_f32(this + 0x1c, -0.5);
                e.mem.set_f32(other + 0x1c, -0.5);
                assert_eq!(relation(e, this, other), 0);

                let this = contact(e, [0.3, -0.4, 0.7], -1.3, case.word(1));
                let other = contact(e, [-0.5, 0.2, 0.8], -0.7, 3);
                let limit = e.mem.alloc(4);
                e.mem.set_f32(limit, 1.7);
                args![this, other, case.word(0) as f32 * 0.3 - 1.1, limit, 0.7f32].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkp1dbilateralconstraintbuildjacobian_object {
    use super::FloatDiff as _;
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::packfile_agents::hkp1dbilateralconstraintbuildjacobian_object;
    const HEADER_ADDEND: u32 = 0x010c_9300;

    const NEGATION_MASK: u32 = 0x010c_44d0;

    #[test]
    fn hk1d_angular_friction_build_jacobian() {
        Diff::new(entry!(
            0x00dc_efb0,
            hkp1dbilateralconstraintbuildjacobian_object::hk1d_angular_friction_build_jacobian(
                u32, u32, u32
            )
        ))
        .havok_float()
        .inputs(&[Input::Of(&[1, 2])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.set_global(HEADER_ADDEND, 1.0 / 8_388_608.0f64);
            for lane in 0..4 {
                e.mem.set_u32(NEGATION_MASK + 4 * lane, 0x8000_0000);
            }
            let info = e.mem.alloc(0x80);
            let mut bodies = [0u32; 2];
            for (bi, body) in bodies.iter_mut().enumerate() {
                *body = e.mem.alloc(0x100);
                let m = if bi == 0 { 1.3f32 } else { 2.7f32 };
                for (row, lanes) in [
                    (0x50u32, [1.0f32, 0.0, 0.0, 0.0]),
                    (0x60, [0.0, 1.0, 0.0, 0.0]),
                    (0x70, [0.0, 0.0, 1.0, 0.0]),
                    (0x30, [m, m + 0.4, m + 0.9, 0.0]),
                ] {
                    for (lane, value) in lanes.into_iter().enumerate() {
                        e.mem.set_f32(*body + row + 4 * lane as u32, value);
                    }
                }
            }
            e.mem.set_u32(info + 0x30, bodies[0]);
            e.mem.set_u32(info + 0x34, bodies[1]);
            let records = e.mem.alloc(0x100);

            e.mem.set_f32(info + 4, 3.1);
            e.mem.set_f32(info + 8, 0.7);
            let axes = e.mem.alloc(0x20);
            for (lane, value) in [0.6f32, -0.3, 0.7, 0.0, -0.2, 0.9, 0.4, 0.0]
                .into_iter()
                .enumerate()
            {
                e.mem.set_f32(axes + 4 * lane as u32, value);
            }
            let pairs = e.mem.alloc(0x10);
            for (i, value) in [10.3f32, 20.7, 30.1, 40.9].into_iter().enumerate() {
                e.mem.set_f32(pairs + 4 * i as u32, value);
            }
            let block = e.mem.alloc(0x20);
            e.mem.set_u32(block, axes);
            e.mem.set_u32(block + 4, pairs);
            e.mem.set_f32(block + 8, 4.3);
            e.mem.set_u32(block + 0xc, case.word(0));
            let cursor = e.mem.alloc(8);
            e.mem.set_u32(cursor, records);
            args![block, info, cursor].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpaabbphantom_sdk {
    use super::hkpagent1nmachineprocess_agent_tracks::monitor_stream;
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::packfile_agents::hkpaabbphantom_sdk;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;

    const SET_ROTATED_DIR: u32 = 0x00c7_f700;

    const FIRE_COLLIDABLE_REMOVED: u32 = 0x00ca_9520;

    fn phantom_with(e: &mut Engine, collidables: &[u32]) -> (u32, u32, u32) {
        let phantom = e.mem.alloc(0xe0);
        let world = e.mem.alloc(0x100);
        let filter = e.mem.alloc(0x40);
        e.mem.set_u32(world + 0x7c, filter);
        e.mem.set_u32(phantom + 8, world);
        let data = e.mem.alloc(4 * collidables.len() as u32 + 4);
        for (i, collidable) in collidables.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *collidable);
        }
        e.mem.set_u32(phantom + 0xd0, data);
        e.mem.set_u32(phantom + 0xd4, collidables.len() as u32);
        e.mem.set_u32(phantom + 0xd8, collidables.len() as u32);
        (phantom, world, filter)
    }

    const SHAPE_RAY_DOUBLE: u32 = 0x0900_0032;

    fn object(e: &mut Engine, size: u32, vt: u32) -> u32 {
        let o = e.mem.alloc(size);
        e.mem.set_u32(o, vt);
        o
    }

    fn ray_input(e: &mut Engine, flag: u8) -> u32 {
        let input = e.mem.alloc(0x30);
        for (i, v) in [2.0f32, 3.0, 4.0, 0.0, 3.0, 4.0, 5.0, 0.0]
            .iter()
            .enumerate()
        {
            e.mem.set_f32(input + 4 * i as u32, *v);
        }
        e.mem.set_u8(input + 0x20, flag);
        e.mem.set_u32(input + 0x24, 0xabcd);
        input
    }

    fn transform(e: &mut Engine) -> u32 {
        let t = e.mem.alloc(0x40);
        let values: [[f32; 4]; 4] = [
            [1.0, 2.0, 3.0, 0.0],
            [4.0, 5.0, 6.0, 0.0],
            [7.0, 8.0, 9.0, 10.0],
            [1.0, 1.0, 1.0, 0.0],
        ];
        for (column, lanes) in values.iter().enumerate() {
            for (lane, value) in lanes.iter().enumerate() {
                e.mem
                    .set_f32(t + 16 * column as u32 + 4 * lane as u32, *value);
            }
        }
        t
    }

    pub(super) fn vtable(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let table = e.mem.alloc(0x40);
        for (offset, target) in slots {
            e.mem.set_u32(table + offset, *target);
        }
        table
    }

    const DISPATCH_FIRST: u32 = 0x0900_0041;

    const DISPATCH_SECOND: u32 = 0x0900_0042;

    const FILTER_DOUBLE: u32 = 0x0900_0033;

    #[test]
    fn hkp_aabb_phantom_is_overlapping_collidable_added() {
        Diff::new(entry!(0x00cf_24d0, hkpaabbphantom_sdk::hkp_aabb_phantom_is_overlapping_collidable_added(Ptr, Ptr, u32) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[Input::Of(&[0x11, 0x33, 0x44])])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);
                let (phantom, _, _) = phantom_with(e, &[0x11, 0x22, 0x33]);
                let out = e.mem.alloc(4);
                e.mem.set_u8(out, 9);
                args![phantom, out, case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hkp_aabb_phantom_cast_ray() {
        Diff::new(entry!(
            0x00cf_26b0,
            hkpaabbphantom_sdk::hkp_aabb_phantom_cast_ray(Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c7_f700])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _stream = monitor_stream(e);
            e.register_double(SET_ROTATED_DIR, |_, _| Ret::default());
            let seen: Rc<RefCell<Vec<Vec<u32>>>> = Rc::new(RefCell::new(Vec::new()));
            let log = Rc::clone(&seen);

            let count = Rc::new(RefCell::new(0u32));
            e.register_double(SHAPE_RAY_DOUBLE, move |e, a| {
                let local: Vec<u32> = (0..10).map(|i| e.mem.u32(a[2] + 4 * i)).collect();
                log.borrow_mut().push([vec![a[0], a[3]], local].concat());
                let mut n = count.borrow_mut();
                *n += 1;
                if *n == 2 {
                    e.mem.set_u8(a[1], 1);
                } else if *n == 1 {
                    e.mem.set_u8(a[1], 0);
                }
                Ret::default()
            });
            let shape_vtable = vtable(e, &[(0x20, SHAPE_RAY_DOUBLE)]);
            let shape = object(e, 0x10, shape_vtable);
            let t = transform(e);
            let mut collidables = Vec::new();
            for _ in 0..3 {
                let c = e.mem.alloc(0x20);
                e.mem.set_u32(c, shape);
                e.mem.set_u32(c + 8, t);
                collidables.push(c);
            }
            let (phantom, _, _filter) = phantom_with(e, &collidables);
            let input = ray_input(e, case.word(0) as u8);
            let output = e.mem.alloc(0x60);
            args![phantom, input, output].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_aabb_phantom_linear_cast() {
        Diff::new(entry!(
            0x00cf_2880,
            hkpaabbphantom_sdk::hkp_aabb_phantom_linear_cast(Ptr, u32, Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 0x222])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            let _stream = monitor_stream(e);

            let world_input = e.mem.alloc(0x80);
            for i in 0..0x20u32 {
                e.mem.set_u32(world_input + 4 * i, 0x5000 + i);
            }
            let dispatcher = e.mem.alloc(0x1000);
            let filter = e.mem.alloc(0x40);
            let disabled = e.mem.alloc(0x20);
            let filter_vtable = vtable(e, &[(4, FILTER_DOUBLE)]);
            e.mem.set_u32(filter + 8, filter_vtable);
            e.register_double(FILTER_DOUBLE, move |e, a| {
                e.mem.set_u8(a[1], u8::from(a[3] != disabled));
                Ret {
                    eax: a[1],
                    ..Ret::default()
                }
            });

            let casting_shape = e.mem.alloc(0x20);
            e.mem.set_u32(casting_shape + 0xc, 1);
            let shape_two = e.mem.alloc(0x20);
            e.mem.set_u32(shape_two + 0xc, 2);
            let shape_three = e.mem.alloc(0x20);
            e.mem.set_u32(shape_three + 0xc, 3);
            let t = transform(e);
            let cast_collidable = e.mem.alloc(0x20);
            e.mem.set_u32(cast_collidable, casting_shape);
            e.mem.set_u32(cast_collidable + 8, t);
            let shapeless = e.mem.alloc(0x20);
            let first = e.mem.alloc(0x20);
            e.mem.set_u32(first, shape_two);
            let second = e.mem.alloc(0x20);
            e.mem.set_u32(second, shape_three);
            let (phantom, world, _) =
                phantom_with(e, &[shapeless, cast_collidable, first, disabled, second]);
            e.mem.set_u32(disabled, shape_two);
            e.mem.set_u32(world + 0x78, world_input);
            e.mem.set_u32(world + 0x7c, filter);
            e.mem.set_u32(world + 0x80, dispatcher);

            e.mem.set_u8(dispatcher + (1 + 0xd) * 0x20 + 2, 1);
            e.mem.set_u8(dispatcher + (1 + 0xd) * 0x20 + 3, 2);
            e.mem.set_u32(dispatcher + 0x9ac + 0x14, DISPATCH_FIRST);
            e.mem.set_u32(dispatcher + 0x9ac + 0x28, DISPATCH_SECOND);
            let inputs: Rc<RefCell<Vec<Vec<u32>>>> = Rc::new(RefCell::new(Vec::new()));
            for double in [DISPATCH_FIRST, DISPATCH_SECOND] {
                let log = Rc::clone(&inputs);
                e.register_double(double, move |e, a| {
                    let input: Vec<u32> = (0..0x1c).map(|i| e.mem.u32(a[2] + 4 * i)).collect();
                    log.borrow_mut().push([a.to_vec(), input].concat());
                    Ret::default()
                });
            }
            let cast_input = e.mem.alloc(0x20);
            for (i, v) in [5.0f32, 6.0, 7.0, 8.0, 2.5, 9.5].iter().enumerate() {
                e.mem.set_f32(cast_input + 4 * i as u32, *v);
            }
            args![phantom, cast_collidable, cast_input, 0x111u32, case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_aabb_phantom_remove_overlapping_collidable() {
        Diff::new(entry!(
            0x00cf_2a60,
            hkpaabbphantom_sdk::hkp_aabb_phantom_remove_overlapping_collidable(Ptr, u32)
        ))
        .goes_by_address(&[FIRE_COLLIDABLE_REMOVED])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0x11, 0x22, 0x33, 0x44])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.register_double(FIRE_COLLIDABLE_REMOVED, |_, _| Ret::default());
            let (phantom, _, _) = phantom_with(e, &[0x11, 0x22, 0x33]);
            args![phantom, case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpackfiledata_sdk {
    use super::hkpackfilewriter_agent::install_allocator;
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::packfile_agents::hkpackfiledata_sdk;

    const GET_ALLOCATED_SIZE: u32 = 0x00d0_6f80;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ADD_REFERENCE: u32 = 0x00c9_0510;

    const MAP_RESERVE: u32 = 0x00cb_1fe0;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const SOURCE_OBJECT_GLOBAL: u32 = 0x0126_8b08;

    const STRING_MAP_CONSTRUCT: u32 = 0x00d8_7790;

    fn statistics_fixture(e: &mut Engine) -> (u32, u32) {
        e.register_double(ARRAY_DOUBLE, |_, _| Ret::default());
        e.register_double(GET_ALLOCATED_SIZE, |_, a| Ret {
            eax: a[1] + 1000,
            ..Ret::default()
        });
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(table + 0x14, ARRAY_DOUBLE);
        let collector = e.mem.alloc(0x20);
        e.mem.set_u32(collector, table);
        let data = e.mem.alloc(0x70);
        for (i, (array, size, capacity)) in [
            (0x100u32, 2u32, 8u32),
            (0x200, 3, 5),
            (0x300, 4, 6),
            (0x400, 5, 7),
        ]
        .into_iter()
        .enumerate()
        {
            let at = data + 0x34 + 0xc * i as u32;
            e.mem.set_u32(at, array);
            e.mem.set_u32(at + 4, size);
            e.mem.set_u32(at + 8, capacity);
        }
        (data, collector)
    }

    const ARRAY_DOUBLE: u32 = 0x0900_0030;

    fn imports_exports_fixture(e: &mut Engine) -> (u32, u32, u32) {
        let imports = e.mem.alloc(0x10);
        let exports = e.mem.alloc(0x18);
        for (i, word) in [10u32, 11, 12, 13].into_iter().enumerate() {
            e.mem.set_u32(imports + 4 * i as u32, word);
        }
        for (i, word) in [20u32, 21, 22, 23, 24, 25].into_iter().enumerate() {
            e.mem.set_u32(exports + 4 * i as u32, word);
        }
        let data = e.mem.alloc(0x70);
        e.mem.set_u32(data + 0x58, imports);
        e.mem.set_u32(data + 0x5c, 2);
        e.mem.set_u32(data + 0x4c, exports);
        e.mem.set_u32(data + 0x50, 3);
        let import_array = e.mem.alloc(0x10);
        let export_array = e.mem.alloc(0x10);
        (data, import_array, export_array)
    }

    fn install_reserve(e: &mut Engine) {
        e.register_double(ARRAY_RESERVE, |e, a| {
            let (array, capacity, element) = (a[1], a[2], a[3]);
            let block = e.mem.alloc(capacity * element + 8);
            let old = e.mem.u32(array);
            let used = e.mem.u32(array + 4) * element;
            for offset in 0..used {
                let byte = e.mem.u8(old + offset);
                e.mem.set_u8(block + offset, byte);
            }
            e.mem.set_u32(array, block);
            e.mem.set_u32(array + 8, capacity);
            Ret::default()
        });
    }

    const SOURCE_DOUBLE: u32 = 0x0900_0060;

    fn object_with_slot_10(e: &mut Engine, target: u32) -> u32 {
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(table + 0x10, target);
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, table);
        object
    }

    #[test]
    fn hkp_packfile_data_calc_content_statistics() {
        Diff::new(entry!(
            0x00e0_5250,
            hkpackfiledata_sdk::hkp_packfile_data_calc_content_statistics(Ptr, u32, u32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 2, 8])])
        .goes_by_address(&[0x00d0_6f80])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x0126_8000, 0x1000);

            let (data, collector) = statistics_fixture(e);
            e.mem.set_u32(data + 0x38, case.word(0));
            args![data, collector, 0u32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_packfile_data_get_imports_exports() {
        Diff::new(entry!(
            0x00e0_5410,
            hkpackfiledata_sdk::hkp_packfile_data_get_imports_exports(Ptr, Ptr, Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00c9_08c0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x0126_8000, 0x1000);

            let _allocator = install_allocator(e);
            install_reserve(e);
            let (data, import_array, export_array) = imports_exports_fixture(e);
            e.mem.set_u32(data + 0x5c, case.word(0));
            args![data, import_array, export_array].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hkp_packfile_data_construct() {
        Diff::new(entry!(0x00e0_5700, hkpackfiledata_sdk::hkp_packfile_data_construct(Ptr) -> Ptr))
            .goes_by_address(&[0x00c8_5750])
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[Input::Of(&[0, 0xdead_beef])])
            .goes_by_address(&[0x00d8_7790])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x0126_8000, 0x1000);

                let _allocator = install_allocator(e);
                for address in [
                    MAP_RESERVE,
                    STRING_MAP_CONSTRUCT,
                    ADD_REFERENCE,
                    REMOVE_REFERENCE,
                ] {
                    e.register_double(address, |_, _| Ret::default());
                }
                let created = e.mem.alloc(0x10);
                e.register_double(SOURCE_DOUBLE, move |_, _| Ret {
                    eax: created,
                    ..Ret::default()
                });
                let source = object_with_slot_10(e, SOURCE_DOUBLE);
                e.mem.set_u32(SOURCE_OBJECT_GLOBAL, source);
                let data = e.mem.alloc(0x70);
                for offset in (0..0x70).step_by(4) {
                    e.mem.set_u32(data + offset, case.word(0));
                }
                args![data].to_vec()
            })
            .goes_by_address(&[0x00cb_1fe0])
            .run()
            .assert_same();
    }
}
mod hkpaabbphantom_service {
    use super::hkpaabbphantom_sdk::vtable;
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::packfile_agents::hkpaabbphantom_service;
    const COPY_PROPERTIES: u32 = 0x00ca_92a0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const WORLD_OBJECT_CONSTRUCT: u32 = 0x00cd_2ce0;

    const FREE_SIZED_SLOT_DOUBLE: u32 = 0x0900_0023;

    const TAKE_SIZED_SLOT_DOUBLE: u32 = 0x0900_0022;

    const TAKE_SLOT_DOUBLE: u32 = 0x0900_0021;

    fn object(e: &mut Engine, size: u32, vt: u32) -> u32 {
        let o = e.mem.alloc(size);
        e.mem.set_u32(o, vt);
        o
    }

    #[test]
    fn hkp_aabb_phantom_clone() {
        Diff::new(entry!(0x00cf_2d50, hkpaabbphantom_service::hkp_aabb_phantom_clone(Ptr) -> Ptr))
            .goes_by_address(&[0x00c8_5750, 0x00cf_2cb0])
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[Input::Of(&[0, 1, 3])])
            .goes_by_address(&[0x00ca_92a0])
            .setup(|e, case| {
                e.map(0x0100_0000, 0x0030_0000);
                e.map(0x00fd_f000, 0x1000);

                e.register_double(WORLD_OBJECT_CONSTRUCT, |_, _| Ret::default());
                e.register_double(COPY_PROPERTIES, |_, _| Ret::default());
                e.register_double(TAKE_SLOT_DOUBLE, |e, a| Ret {
                    eax: e.mem.alloc(a[1]),
                    ..Ret::default()
                });

                e.register_double(TAKE_SIZED_SLOT_DOUBLE, |e, a| {
                    let wanted = e.mem.u32(a[1]);
                    e.mem.set_u32(a[1], wanted + 6);
                    Ret {
                        eax: e.mem.alloc(wanted + 6),
                        ..Ret::default()
                    }
                });
                e.register_double(FREE_SIZED_SLOT_DOUBLE, |_, _| Ret::default());
                let allocator_vtable = vtable(
                    e,
                    &[
                        (4, TAKE_SLOT_DOUBLE),
                        (0xc, TAKE_SIZED_SLOT_DOUBLE),
                        (0x10, FREE_SIZED_SLOT_DOUBLE),
                    ],
                );
                let router = e.mem.alloc(0x20);
                let allocator = object(e, 0x10, allocator_vtable);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| Ret {
                    eax: router,
                    ..Ret::default()
                });
                let phantom = e.mem.alloc(0xe0);
                e.mem.set_u32(phantom + 0x2c, 0x4242);
                for i in 0..8u32 {
                    e.mem.set_u32(phantom + 0xb0 + 4 * i, 0x300 + i);
                }

                let overlap = e.mem.alloc(8);
                e.mem.set_u32(overlap, 0xaa);
                e.mem.set_u32(overlap + 4, 0xbb);
                let listeners = e.mem.alloc(12);
                for i in 0..3u32 {
                    e.mem.set_u32(listeners + 4 * i, 0xc0 + i);
                }
                e.mem.set_u32(phantom + 0x8c, overlap);
                e.mem.set_u32(phantom + 0x90, 2);
                e.mem.set_u32(phantom + 0x94, 2);
                e.mem.set_u32(phantom + 0x98, listeners);
                e.mem.set_u32(phantom + 0x9c, case.word(0));
                e.mem.set_u32(phantom + 0xa0, 3);
                args![phantom].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkpackfiledata_service {
    use super::hkpackfilewriter_agent::install_allocator;
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::packfile_agents::hkpackfiledata_service;
    const EASY_FREE: u32 = 0x00c8_56c0;

    const MAP_CLEAR: u32 = 0x00cb_1a60;

    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;

    const NO_EFFECT: u32 = 0x00a2_9680;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const STRING_MAP_CLEAR: u32 = 0x00d8_7760;

    const STRING_MAP_DESTRUCT: u32 = 0x00d8_77d0;

    fn destruct_fixture(e: &mut Engine) -> (u32, u32) {
        for address in [
            EASY_FREE,
            MAP_CLEAR,
            STRING_MAP_CLEAR,
            STRING_MAP_DESTRUCT,
            MAP_CLEAR_AND_DEALLOCATE,
            NO_EFFECT,
            REMOVE_REFERENCE,
        ] {
            e.register_double(address, |_, _| Ret::default());
        }
        let pointers = e.mem.alloc(8);
        e.mem.set_u32(pointers, 0xa1);
        e.mem.set_u32(pointers + 4, 0xa2);
        let chunks = e.mem.alloc(0x18);
        for (i, word) in [0xb1u32, 0x10, 0, 0xb2, 0x20, 0].into_iter().enumerate() {
            e.mem.set_u32(chunks + 4 * i as u32, word);
        }
        let data = e.mem.alloc(0x70);
        e.mem.set_u32(data + 0xc, 0xc1);
        e.mem.set_u32(data + 0x2c, 0xd1);
        e.mem.set_u32(data + 0x30, 0);
        e.mem.set_u32(data + 0x34, pointers);
        e.mem.set_u32(data + 0x38, 2);
        e.mem.set_u32(data + 0x3c, 4);
        e.mem.set_u32(data + 0x40, chunks);
        e.mem.set_u32(data + 0x44, 2);
        e.mem.set_u32(data + 0x48, 0x8000_0002);
        e.mem.set_u32(data + 0x4c, 0x2000);
        e.mem.set_u32(data + 0x50, 3);
        e.mem.set_u32(data + 0x54, 5);
        e.mem.set_u32(data + 0x58, 0x3000);
        e.mem.set_u32(data + 0x5c, 1);
        e.mem.set_u32(data + 0x60, 6);
        (data, pointers)
    }

    #[test]
    fn hkp_packfile_data_destruct() {
        Diff::new(entry!(
            0x00e0_57c0,
            hkpackfiledata_service::hkp_packfile_data_destruct(Ptr)
        ))
        .goes_by_address(&[0x00e0_5370, 0x00c8_5750, 0x00c8_56c0, 0x00d8_77d0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .goes_by_address(&[0x00cb_1a90, 0x00a2_9680])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x0126_8000, 0x1000);

            let _allocator = install_allocator(e);
            let (data, _pointers) = destruct_fixture(e);
            e.mem.set_u32(data + 0x38, case.word(0));
            args![data].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkp1dbilateralconstraintbuildjacobian_state {
    use super::hkp1dbilateralconstraintbuildjacobian_collection::data;
    use super::hkp1dbilateralconstraintbuildjacobian_collection::store;
    use super::hkp1dbilateralconstraintbuildjacobian_dispatch::atoms;
    use super::hkp1dbilateralconstraintbuildjacobian_dispatch::cursor;
    use super::FloatDiff as _;
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::packfile_agents::hkp1dbilateralconstraintbuildjacobian_state;
    const AXES: u32 = 0x0126_8370;

    const HEADER_ADDEND: u32 = 0x010c_9300;

    const ONES: u32 = 0x010e_c7f0;

    type Lanes = [f32; 4];

    fn load(e: &Engine, address: u32) -> Lanes {
        [0, 1, 2, 3].map(|lane| e.mem.f32(address + 4 * lane))
    }

    #[test]
    fn hk_add_velocity_build_jacobian() {
        Diff::new(entry!(
            0x00dc_edd0,
            hkp1dbilateralconstraintbuildjacobian_state::hk_add_velocity_build_jacobian(
                u32, u32, u32
            )
        ))
        .havok_float()
        .inputs(&[Input::Of(&[0, 0x1234])])
        .setup(|e, case| {
            e.map(HEADER_ADDEND, 8);
            e.mem.set_f64(HEADER_ADDEND, 1.0 / 8_388_608.0);
            e.map(ONES, 16);
            store(e, ONES, [1.0; 4]);
            e.map(AXES, 48);
            store(e, AXES, [1.0, 0.0, 0.0, 0.0]);
            store(e, AXES + 0x10, [0.0, 1.0, 0.0, 0.0]);
            store(e, AXES + 0x20, [0.0, 0.0, 1.0, 0.0]);

            let (cursor, _buffer) = cursor(e);
            let vector = e.mem.alloc(0x10);
            store(e, vector, [2.3, 3.1, 4.7, 5.9]);
            args![vector, case.word(0), cursor].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_set_center_of_mass_build_jacobian() {
        Diff::new(entry!(
            0x00dc_ee10,
            hkp1dbilateralconstraintbuildjacobian_state::hk_set_center_of_mass_build_jacobian(
                u32, u32, u32
            )
        ))
        .havok_float()
        .inputs(&[Input::Of(&[0, 10])])
        .setup(|e, case| {
            e.map(HEADER_ADDEND, 8);
            e.mem.set_f64(HEADER_ADDEND, 1.0 / 8_388_608.0);
            e.map(ONES, 16);
            store(e, ONES, [1.0; 4]);
            e.map(AXES, 48);
            store(e, AXES, [1.0, 0.0, 0.0, 0.0]);
            store(e, AXES + 0x10, [0.0, 1.0, 0.0, 0.0]);
            store(e, AXES + 0x20, [0.0, 0.0, 1.0, 0.0]);

            let (cursor, _buffer) = cursor(e);
            let first = e.mem.alloc(0x30);
            let second = e.mem.alloc(0x30);
            for row in 0..3u32 {
                store(e, first + 0x10 * row, [row as f32 + 1.3; 4]);
                store(
                    e,
                    second + 0x10 * row,
                    [row as f32 + case.word(0) as f32 + 0.7; 4],
                );
            }
            args![first, second, cursor].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn scaled_records_agree_and_differ_in_the_header_and_cursor() {
        Diff::new(entry!(0x00dc_f460, hkp1dbilateralconstraintbuildjacobian_state::scaled_records_agree_and_differ_in_the_header_and_cursor(u32, u32, u32, f32))).havok_float()
            .inputs(&[Input::Of(&[0, 1, 3])])
            .setup(|e, case| {
                e.map(HEADER_ADDEND, 8);
                e.mem.set_f64(HEADER_ADDEND, 1.0 / 8_388_608.0);
                e.map(ONES, 16);
                store(e, ONES, [1.0; 4]);
                e.map(AXES, 48);
                store(e, AXES, [1.0, 0.0, 0.0, 0.0]);
                store(e, AXES + 0x10, [0.0, 1.0, 0.0, 0.0]);
                store(e, AXES + 0x20, [0.0, 0.0, 1.0, 0.0]);

                let data_check = data(e, 0.5, 4.0);
                let atoms = atoms(e, [[0.0; 4], [0.0; 4], [0.0, 0.0, 1.0, 0.0]]);
                let plain = e.mem.alloc(0x100);
                e.call(0x00dc_f720, &args![atoms, data_check, plain, 3.0f32]);
                assert_eq!(load(e, plain + 0x10)[..3], [0.0, 1.0, 0.0]);
                assert_eq!(load(e, plain + 0x20)[..3], [2.0, 0.0, 0.0]);
                let denom = x87_store32(x87_add(10.0, 1.0 / 8_388_608.0));
                assert_eq!(e.mem.u32(plain + 0x2c), denom);
                assert_eq!(
                    e.mem.u32(plain + 0x1c),
                    x87_store32(x87_div(4.0, x87_load32(denom)))
                );
                assert_eq!(e.mem.f32(plain + 0xc), 1.5);

                assert_eq!(e.mem.f32(plain), 0.0);

                let orphan = e.mem.alloc(0x100);
                let data_diff = data(e, 0.7, 4.3);
                args![atoms, data_diff, orphan, case.word(0) as f32 * 0.7 + 0.3].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn scaled_records_agree_and_differ_in_the_header_and_cursor_ov2() {
        Diff::new(entry!(0x00dc_f5b0, hkp1dbilateralconstraintbuildjacobian_state::scaled_records_agree_and_differ_in_the_header_and_cursor_ov2(u32, u32, u32, f32))).havok_float()
            .inputs(&[Input::Of(&[0, 1, 3])])
            .setup(|e, case| {
                e.map(HEADER_ADDEND, 8);
                e.mem.set_f64(HEADER_ADDEND, 1.0 / 8_388_608.0);
                e.map(ONES, 16);
                store(e, ONES, [1.0; 4]);
                e.map(AXES, 48);
                store(e, AXES, [1.0, 0.0, 0.0, 0.0]);
                store(e, AXES + 0x10, [0.0, 1.0, 0.0, 0.0]);
                store(e, AXES + 0x20, [0.0, 0.0, 1.0, 0.0]);

                let data_check = data(e, 0.5, 4.0);
                let atoms = atoms(e, [[0.0; 4], [0.0; 4], [0.0, 0.0, 1.0, 0.0]]);
                let plain = e.mem.alloc(0x100);
                e.call(0x00dc_f720, &args![atoms, data_check, plain, 3.0f32]);
                assert_eq!(load(e, plain + 0x10)[..3], [0.0, 1.0, 0.0]);
                assert_eq!(load(e, plain + 0x20)[..3], [2.0, 0.0, 0.0]);
                let denom = x87_store32(x87_add(10.0, 1.0 / 8_388_608.0));
                assert_eq!(e.mem.u32(plain + 0x2c), denom);
                assert_eq!(
                    e.mem.u32(plain + 0x1c),
                    x87_store32(x87_div(4.0, x87_load32(denom)))
                );
                assert_eq!(e.mem.f32(plain + 0xc), 1.5);

                assert_eq!(e.mem.f32(plain), 0.0);

                let orphan = e.mem.alloc(0x100);
                e.call(0x00dc_f460, &args![atoms, data_check, orphan, 3.0f32]);
                for offset in [0x0c, 0x1c, 0x2c, 0x10, 0x20] {
                    assert_eq!(e.mem.u32(orphan + offset), e.mem.u32(plain + offset));
                }

                let (cursor, _buffer) = cursor(e);
                let data_diff = data(e, 0.7, 4.3);
                args![atoms, data_diff, cursor, case.word(0) as f32 * 0.7 + 0.3].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn scaled_records_agree_and_differ_in_the_header_and_cursor_ov3() {
        Diff::new(entry!(0x00dc_f720, hkp1dbilateralconstraintbuildjacobian_state::scaled_records_agree_and_differ_in_the_header_and_cursor_ov3(u32, u32, u32, f32))).havok_float()
            .inputs(&[Input::Of(&[0, 1, 3])])
            .setup(|e, case| {
                e.map(HEADER_ADDEND, 8);
                e.mem.set_f64(HEADER_ADDEND, 1.0 / 8_388_608.0);
                e.map(ONES, 16);
                store(e, ONES, [1.0; 4]);
                e.map(AXES, 48);
                store(e, AXES, [1.0, 0.0, 0.0, 0.0]);
                store(e, AXES + 0x10, [0.0, 1.0, 0.0, 0.0]);
                store(e, AXES + 0x20, [0.0, 0.0, 1.0, 0.0]);

                let data = data(e, 0.7, 4.3);
                let atoms = atoms(e, [[0.3, -0.4, 0.5, 0.0], [0.0; 4], [0.2, -0.3, 0.9, 0.0]]);
                let plain = e.mem.alloc(0x100);
                args![atoms, data, plain, case.word(0) as f32 * 0.7 + 0.3].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk1d_linear_bilateral_constraint_user_tau_build_jacobian() {
        Diff::new(entry!(0x00dc_f880, hkp1dbilateralconstraintbuildjacobian_state::hk1d_linear_bilateral_constraint_user_tau_build_jacobian(u32, u32, u32))).havok_float()
            .inputs(&[Input::Of(&[0, 7])])
            .setup(|e, case| {
                e.map(HEADER_ADDEND, 8);
                e.mem.set_f64(HEADER_ADDEND, 1.0 / 8_388_608.0);
                e.map(ONES, 16);
                store(e, ONES, [1.0; 4]);
                e.map(AXES, 48);
                store(e, AXES, [1.0, 0.0, 0.0, 0.0]);
                store(e, AXES + 0x10, [0.0, 1.0, 0.0, 0.0]);
                store(e, AXES + 0x20, [0.0, 0.0, 1.0, 0.0]);

                let (cursor, _buffer) = cursor(e);
                let data = data(e, 0.7, 4.3);
                let atoms = atoms(
                    e,
                    [
                        [0.3, -0.4, 0.5, 0.0],
                        [0.2, 0.7, 2.3, 0.0],
                        [0.3, -0.4, 0.9, 0.0],
                    ],
                );
                e.mem.set_f32(atoms + 0x30, case.word(0) as f32 * 0.3 + 0.1);
                e.mem.set_u32(atoms + 0x34, 0x7f80_0001);
                args![atoms, data, cursor].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn hk1d_linear_limit_build_jacobian() {
        Diff::new(entry!(
            0x00dc_fa30,
            hkp1dbilateralconstraintbuildjacobian_state::hk1d_linear_limit_build_jacobian(
                u32, u32, u32
            )
        ))
        .havok_float()
        .inputs(&[Input::Of(&[0, 6, 9])])
        .setup(|e, case| {
            e.map(HEADER_ADDEND, 8);
            e.mem.set_f64(HEADER_ADDEND, 1.0 / 8_388_608.0);
            e.map(ONES, 16);
            store(e, ONES, [1.0; 4]);
            e.map(AXES, 48);
            store(e, AXES, [1.0, 0.0, 0.0, 0.0]);
            store(e, AXES + 0x10, [0.0, 1.0, 0.0, 0.0]);
            store(e, AXES + 0x20, [0.0, 0.0, 1.0, 0.0]);

            let (cursor, _buffer) = cursor(e);
            let data = data(e, 0.7, 4.3);
            let atoms = atoms(
                e,
                [
                    [0.3, -0.4, 0.5, 0.0],
                    [0.2, 0.7, 2.3, 0.0],
                    [0.3, -0.4, 0.9, 0.0],
                ],
            );
            e.mem.set_f32(atoms + 0x30, 8.3);
            e.mem.set_f32(atoms + 0x34, case.word(0) as f32 * 0.7 + 0.3);
            args![atoms, data, cursor].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkpackfilewriter_state {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::packfile_agents::hkpackfilewriter_state;
    use engine_typed::havok::HAVOK;
    const SOURCE_OBJECT_GLOBAL: u32 = 0x0126_8b08;

    const SETTER_DOUBLE: u32 = 0x0900_0023;

    const SOURCE_DOUBLE: u32 = 0x0900_0022;

    #[test]
    fn hkp_packfile_writer_set_contents() {
        Diff::new(entry!(
            0x00db_da50,
            hkpackfilewriter_state::hkp_packfile_writer_set_contents(Ptr, u32, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[Input::Of(&[0, 0x11])])
        .setup(|e, case| {
            e.map(0x0100_0000, 0x0030_0000);
            e.map(0x00fd_f000, 0x1000);

            e.register_double(SETTER_DOUBLE, |_, _| Ret::default());
            let source_table = e.mem.alloc(0x20);
            e.mem.set_u32(source_table + 0x14, SOURCE_DOUBLE);
            let source = e.mem.alloc(0x10);
            e.mem.set_u32(source, source_table);
            e.mem.set_u32(SOURCE_OBJECT_GLOBAL, source);
            let table = e.mem.alloc(0x20);
            e.mem.set_u32(table + 0xc, SETTER_DOUBLE);
            let this = e.mem.alloc(0x20);
            e.mem.set_u32(this, table);
            // The writer must keep the original table across the registry lookup.
            let replace_table = case.word(0) == 0;
            let replacement = e.mem.alloc(0x20);
            e.register_double(SOURCE_DOUBLE, move |e, _| {
                if replace_table {
                    e.mem.set_u32(this, replacement);
                }
                Ret {
                    eax: 0x5555,
                    ..Ret::default()
                }
            });
            args![this, case.word(0), 0x22u32, 0x33u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod forwarded_words_streaming {
    use engine_core::prelude::*;
    use engine_core::typed::diff::{Diff, Input};
    use engine_typed::havok::packfile_agents::forwarded_words_streaming::print_formatted_arguments;
    #[test]
    fn check_print_formatted_arguments() {
        Diff::new((0x00cc_0410, print_formatted_arguments as AbiFn))
            .goes_by_address(&[0x00cb_0f50, 0x00cc_0080])
            .inputs(&[Input::Of(&[0, 8, 0xffffffff])])
            .setup(|e, case| {
                let stream = e.mem.alloc(12);
                e.mem.set_u32(stream + 8, 0x55);
                e.register_double(0x00cb_0f50, |e, a| {
                    let v = e.mem.u32(a[3] + 4);
                    e.mem.set_u32(a[0], v);
                    Ret::default()
                });
                e.register_double(0x00cc_0080, |_, _| Ret::default());
                vec![stream, 0x4444, 7, case.word(0)]
            })
            .run()
            .assert_same();
    }
}
