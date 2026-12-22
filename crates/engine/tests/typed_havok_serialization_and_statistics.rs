//! Differential fixtures for Havok serialization and statisticss.
use engine as _;
type Observations<T> = std::rc::Rc<std::cell::RefCell<Vec<T>>>;
mod hksolverallocator_callback {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::serialization_and_statistics::hksolverallocator_callback;
    const ENTER_CRITICAL_SECTION: u32 = 0x00fd_f05c;

    const LEAVE_CRITICAL_SECTION: u32 = 0x00fd_f100;

    const MEM_MOVE: u32 = 0x00d2_cc70;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    #[test]
    fn allocator() {
        Diff::new(entry!(
            0x00d5_ecc0,
            hksolverallocator_callback::allocator(Ptr, u32, i32, i32, u32, i32)
        ))
        .goes_by_address(&[0x00d2_cc70, 0x00c9_08c0])
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])])
        .setup(|e, case| {
            e.register(ENTER_CRITICAL_SECTION, |_, _| Ret::default());
            e.register(LEAVE_CRITICAL_SECTION, |_, _| Ret::default());
            e.register(MEM_MOVE, |e, a| {
                let bytes = e.mem.bytes(a[1], a[2]);
                e.mem.write(a[0], &bytes);
                Ret::default()
            });
            e.register_double(ARRAY_RESERVE, |e, a| {
                let (array, wanted, elem_size) = (a[1], a[2], a[3]);
                let old = e.mem.u32(array);
                let size = e.mem.u32(array + 4);
                let data = e.mem.alloc(wanted * elem_size);
                if size > 0 {
                    let kept = e.mem.bytes(old, size * elem_size);
                    e.mem.write(data, &kept);
                }
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 8, wanted);
                Ret::default()
            });
            let insert = [1u32, 0, 5, 8][case.word(0) as usize];
            let array = e.mem.alloc(12);
            let data = e.mem.alloc(32);
            let source = e.mem.alloc(8 * insert.max(1));
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 4, 2);
            e.mem.set_u32(array + 8, 4);
            e.mem.set_u32(data + 8, 7);
            for i in 0..insert.max(1) {
                e.mem.set_u32(source + 8 * i, 9 + i);
                e.mem.set_u32(source + 8 * i + 4, 19 + i);
            }
            args![array, 0u32, 1u32, 0u32, source, insert].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hksolverallocator_computation {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::serialization_and_statistics::hksolverallocator_computation;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hk_solver_allocator_buf_free() {
        Diff::new(entry!(
            0x00d5_eb10,
            hksolverallocator_computation::hk_solver_allocator_buf_free(Ptr, u32, u32)
        ))
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let this = e.mem.alloc(0x180);
            let block = e.mem.alloc(80);
            e.mem.set_u32(this + 12, block + 80);
            e.mem.set_u32(this + 0x10, 2);
            let free = e.mem.alloc(8);
            e.mem.set_u32(this + 0x18, free);
            e.mem.set_u32(this + 0x1c, 1);
            e.mem.set_u32(free, block);
            e.mem.set_u32(free + 4, 32);
            e.register_double(0x00fd_f05c, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });
            e.register_double(0x00fd_f100, |_, _| Ret {
                eax: 0,
                ..Ret::default()
            });

            args![this, block + 32, 48u32 - 16 * case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkserializeutil_conversion {
    use engine_typed::havok::serialization_and_statistics::ForwardingPackfileListerer;

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::serialization_and_statistics::hkserializeutil_conversion;
    const APPLY_PATCHES: u32 = 0x00db_a0d0;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const CLASS_GET_DESCRIBED_VERSION: u32 = 0x00d4_7120;

    const CRT_MEMSET: u32 = 0x00ec_61c0;

    const CURRENT_CONTENTS_VERSION: u32 = 0x010c_f830;

    const CURRENT_VERSION: u32 = 0x00dc_0fb0;

    const DATA_CLASS_DESTRUCTOR: u32 = 0x00db_a660;

    const DATA_CLASS_GET_NAME: u32 = 0x00db_a680;

    const DATA_OBJECT_CONSTRUCTOR: u32 = 0x00db_a760;

    const DATA_OBJECT_COPY_CONSTRUCTOR: u32 = 0x00db_a780;

    const DATA_OBJECT_DESTRUCTOR: u32 = 0x00db_a7f0;

    const DATA_OBJECT_GET_CLASS: u32 = 0x00db_a850;

    const DATA_OBJECT_GET_HANDLE: u32 = 0x00db_a810;

    const DATA_OBJECT_IS_NULL: u32 = 0x00db_a980;

    const DEPRECATED_LOADER_SINGLETON: u32 = 0x0126_9b74;

    const DICT_CONSTRUCTOR: u32 = 0x00dc_8030;

    const DICT_DESTRUCTOR: u32 = 0x00dc_8080;

    const DICT_GET_CONTENTS: u32 = 0x00dc_72a0;

    const ISTREAM_CONSTRUCTOR: u32 = 0x00dc_c6a0;

    const ISTREAM_DESTRUCTOR: u32 = 0x00dc_c160;

    const KEY_CLASS_VERSION: u32 = 0x010c_fa58;

    const KEY_CONTENTS_VERSION: u32 = 0x010c_fa48;

    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1cb0;

    const MEMORY_COMPARE: u32 = 0x00cb_1290;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEMORY_SET: u32 = 0x00cb_1280;

    const MEM_UTIL_COPY: u32 = 0x00d2_caa0;

    const MEM_UTIL_SET: u32 = 0x00d2_cab0;

    const MESSAGE_STREAM_NOT_OK: u32 = 0x010c_fab8;

    const MESSAGE_STREAM_NULL: u32 = 0x010c_facc;

    const MESSAGE_UNABLE_TO_DETECT: u32 = 0x010c_fa94;

    const MESSAGE_WRONG_PLATFORM: u32 = 0x010c_f9d8;

    const NATIVE_PACKFILE_LOAD: u32 = 0x00dc_0cd0;

    const PATCH_MANAGER_GET_UID: u32 = 0x00db_7dd0;

    const PATCH_MANAGER_SINGLETON: u32 = 0x0126_9b70;

    const PLATFORM_LAYOUT_RULES: u32 = 0x011b_7b88;

    const RECOMPUTE_PATCH_DEPENDENCIES: u32 = 0x00db_8670;

    const REGISTRIES_SINGLETON: u32 = 0x0126_8b08;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const STRING_BUF_CONSTRUCTOR: u32 = 0x00d6_1a50;

    const STRING_CHR: u32 = 0x00cb_1140;

    const STRING_COMPARE: u32 = 0x00cb_0fa0;

    const STRING_LEN: u32 = 0x00cb_10d0;

    const STRING_MAP_CONSTRUCTOR: u32 = 0x00d8_7790;

    const STRING_MAP_DESTRUCTOR: u32 = 0x00d8_77d0;

    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;

    const STRING_PTR_CONSTRUCTOR: u32 = 0x00cb_0a60;

    const STRING_PTR_DESTRUCTOR: u32 = 0x00cb_0c00;

    const STRING_PTR_PRINTF: u32 = 0x00cb_0c70;

    const STRING_PTR_SET: u32 = 0x00cb_0c50;

    const STRING_STR: u32 = 0x00cb_1130;

    const STRING_TO_INT: u32 = 0x00cb_10f0;

    const TAGFILE_READER_CONSTRUCTOR: u32 = 0x00dc_5d30;

    const TAGFILE_READER_DETECT_FORMAT: u32 = 0x00dc_ca60;

    const TAGFILE_READER_LOAD: u32 = 0x00dc_5d50;

    const TAG_PACKFILE_OPEN: u32 = 0x010c_fa68;

    const TAG_PACKFILE_OPEN_CLOSE: u32 = 0x010c_fa74;

    const TAG_PACKFILE_OPEN_SPACE: u32 = 0x010c_fa84;

    const TO_OBJECT_WITH_REGISTRY: u32 = 0x00dc_32c0;

    const TO_RESOURCE_WITH_REGISTRY: u32 = 0x00dc_3300;

    const TYPE_INFO_REGISTRY_MERGE: u32 = 0x00d4_7970;

    const VERSION_3_0_0: u32 = 0x010c_fa28;

    const VERSION_3_1_0: u32 = 0x010c_fa3c;

    const VERSION_ERROR: u32 = 0x010c_fa34;

    const WORLD_CONSTRUCTOR: u32 = 0x00db_b360;

    const WORLD_DESTRUCTOR: u32 = 0x00db_b3f0;

    const WORLD_GET_CONTENTS: u32 = 0x00db_b620;

    const WORLD_SET_CLASS_REGISTRY: u32 = 0x00db_b490;

    const WORLD_SET_CONTENTS: u32 = 0x00db_b730;

    const WORLD_WRAP_OBJECT: u32 = 0x00db_b4f0;

    const CLASS_REGISTRY_LOOKUP: u32 = 0x0a40_0010;

    const EXTERNAL: &[u32] = &[
        MEMORY_ROUTER,
        STRING_PTR_CONSTRUCTOR,
        STRING_PTR_DESTRUCTOR,
        STRING_PTR_ASSIGN,
        STRING_PTR_SET,
        STRING_PTR_PRINTF,
        STRING_STR,
        STRING_LEN,
        STRING_CHR,
        STRING_COMPARE,
        MEMORY_COMPARE,
        MEMORY_SET,
        STRING_TO_INT,
        MEM_UTIL_SET,
        MEM_UTIL_COPY,
        CRT_MEMSET,
        STRING_BUF_CONSTRUCTOR,
        ARRAY_RESERVE,
        REMOVE_REFERENCE,
        STRING_MAP_CONSTRUCTOR,
        STRING_MAP_DESTRUCTOR,
        TYPE_INFO_REGISTRY_MERGE,
        CURRENT_VERSION,
        NATIVE_PACKFILE_LOAD,
        TAGFILE_READER_CONSTRUCTOR,
        TAGFILE_READER_LOAD,
        TAGFILE_READER_DETECT_FORMAT,
        WORLD_CONSTRUCTOR,
        WORLD_DESTRUCTOR,
        WORLD_SET_CONTENTS,
        WORLD_GET_CONTENTS,
        WORLD_SET_CLASS_REGISTRY,
        WORLD_WRAP_OBJECT,
        DICT_CONSTRUCTOR,
        DICT_DESTRUCTOR,
        DICT_GET_CONTENTS,
        DATA_OBJECT_CONSTRUCTOR,
        DATA_OBJECT_COPY_CONSTRUCTOR,
        DATA_OBJECT_DESTRUCTOR,
        DATA_OBJECT_IS_NULL,
        DATA_OBJECT_GET_CLASS,
        DATA_OBJECT_GET_HANDLE,
        DATA_CLASS_DESTRUCTOR,
        DATA_CLASS_GET_NAME,
        TO_OBJECT_WITH_REGISTRY,
        TO_RESOURCE_WITH_REGISTRY,
        CLASS_GET_DESCRIBED_VERSION,
        RECOMPUTE_PATCH_DEPENDENCIES,
        PATCH_MANAGER_GET_UID,
        APPLY_PATCHES,
        MAP_GET_WITH_DEFAULT,
        ISTREAM_CONSTRUCTOR,
        ISTREAM_DESTRUCTOR,
    ];

    const LISTENER_CALLBACK: u32 = 0x0a70_000c;

    const REGISTRIES_SLOTS: u32 = 0x0a20_0000;

    const STRINGS: &[(u32, &str)] = &[
        (VERSION_3_0_0, "Havok-3.0.0"),
        (VERSION_3_1_0, "Havok-3.1.0"),
        (VERSION_ERROR, "error"),
        (KEY_CLASS_VERSION, "classversion"),
        (KEY_CONTENTS_VERSION, "contentsversion"),
        (TAG_PACKFILE_OPEN, "<hkpackfile"),
        (TAG_PACKFILE_OPEN_SPACE, "<hkpackfile "),
        (TAG_PACKFILE_OPEN_CLOSE, "<hkpackfile>"),
        (CURRENT_CONTENTS_VERSION, "Havok-7.1.0-r1"),
        (
            MESSAGE_UNABLE_TO_DETECT,
            "Unable to detect format from stream",
        ),
        (MESSAGE_STREAM_NOT_OK, "Stream is not ok"),
        (MESSAGE_STREAM_NULL, "Stream pointer is null"),
        (MESSAGE_WRONG_PLATFORM, "Wrong platform for packfile"),
    ];

    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    fn clear_word(e: &mut Engine, a: &[u32]) -> Ret {
        e.mem.set_u32(a[0], 0);
        answer(a[0])
    }

    fn install_singletons(e: &mut Engine) -> u32 {
        let class_registry = object_with_slots(e, &[(0x10, CLASS_REGISTRY_LOOKUP)]);
        e.register_double(CLASS_REGISTRY_LOOKUP, |_, _| answer(0));
        e.register(REGISTRIES_SLOTS + 0xc, |_, _| answer(0x7001));
        e.register_double(REGISTRIES_SLOTS + 0x10, move |_, _| answer(class_registry));
        let registries = object_with_slots(
            e,
            &[
                (0xc, REGISTRIES_SLOTS + 0xc),
                (0x10, REGISTRIES_SLOTS + 0x10),
            ],
        );
        e.mem.set_u32(REGISTRIES_SINGLETON, registries);
        for slot in [0x10, 0x14, 0x18] {
            e.register_double(DEPRECATED_SLOTS + slot, move |_, _| answer(0xd000 + slot));
        }
        let deprecated = object_with_slots(
            e,
            &[
                (0x10, DEPRECATED_SLOTS + 0x10),
                (0x14, DEPRECATED_SLOTS + 0x14),
                (0x18, DEPRECATED_SLOTS + 0x18),
            ],
        );
        e.mem.set_u32(DEPRECATED_LOADER_SINGLETON, deprecated);
        e.mem.set_u32(PATCH_MANAGER_SINGLETON, 0x7002);
        class_registry
    }

    fn mem_cmp(e: &mut Engine, a: &[u32]) -> Ret {
        let (x, y) = (e.mem.bytes(a[0], a[2]), e.mem.bytes(a[1], a[2]));
        answer(u32::from(x != y))
    }

    fn mem_copy(e: &mut Engine, a: &[u32]) -> Ret {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        answer(a[0])
    }

    fn mem_set(e: &mut Engine, a: &[u32]) -> Ret {
        e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
        answer(a[0])
    }

    fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for (slot, target) in slots {
            e.mem.set_u32(vtable + slot, *target);
        }
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, vtable);
        object
    }

    fn store_first_word(e: &mut Engine, a: &[u32]) -> Ret {
        e.mem.set_u32(a[0], a[1]);
        answer(a[0])
    }

    fn str_chr(e: &mut Engine, a: &[u32]) -> Ret {
        let text = e.mem.cstr(a[0]);
        let at = text.iter().position(|c| u32::from(*c) == a[1]);
        answer(at.map_or(0, |i| a[0] + i as u32))
    }

    fn str_cmp(e: &mut Engine, a: &[u32]) -> Ret {
        answer(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
    }

    fn str_len(e: &mut Engine, a: &[u32]) -> Ret {
        answer(e.mem.cstr(a[0]).len() as u32)
    }

    fn str_str(e: &mut Engine, a: &[u32]) -> Ret {
        let haystack = e.mem.cstr(a[0]);
        let needle = e.mem.cstr(a[1]);
        let at = haystack
            .windows(needle.len())
            .position(|window| window == needle.as_slice());
        answer(at.map_or(0, |i| a[0] + i as u32))
    }

    fn string_ptr_assign(e: &mut Engine, a: &[u32]) -> Ret {
        if a[1] == 0 {
            e.mem.set_u32(a[0], 0);
        } else {
            let text = e.mem.cstr(a[1]);
            let copy = e.mem.alloc(text.len() as u32 + 1);
            e.mem.set_cstr(copy, &text);
            e.mem.set_u32(a[0], copy | 1);
        }
        Ret::default()
    }

    fn string_ptr_set(e: &mut Engine, a: &[u32]) -> Ret {
        let text = e.mem.bytes(a[1], a[2]);
        let copy = e.mem.alloc(a[2] + 1);
        e.mem.set_cstr(copy, &text);
        e.mem.set_u32(a[0], copy | 1);
        Ret::default()
    }

    fn to_int(e: &mut Engine, a: &[u32]) -> Ret {
        let text = String::from_utf8(e.mem.cstr(a[0])).unwrap();
        answer(text.trim().parse::<i32>().map_or(a[1], |n| n as u32))
    }

    fn zero(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }

    const DEPRECATED_SLOTS: u32 = 0x0a30_0000;

    #[test]
    fn forwarding_packfile_listerer_add_data_object_callback() {
        Diff::new(entry!(0x00d4_9420, hkserializeutil_conversion::forwarding_packfile_listerer_add_data_object_callback(Ptr<ForwardingPackfileListerer>, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                let handle_class: u32 = 0;
                let callback = |e: &mut Engine, a: &[u32]| {
                    e.mem.set_u32(a[1], 0xbad);
                    Ret::default()
                };
                e.map(0x010c_f000, 0x1000);
                e.map(0x011b_7000, 0x1000);
                e.map(0x0126_8000, 0x2000);
                for address in EXTERNAL {
                    e.register(*address, zero);
                }
                e.register(STRING_STR, str_str);
                e.register(STRING_LEN, str_len);
                e.register(STRING_CHR, str_chr);
                e.register(STRING_COMPARE, str_cmp);
                e.register(MEMORY_COMPARE, mem_cmp);
                e.register(MEMORY_SET, mem_set);
                e.register(MEM_UTIL_SET, mem_set);
                e.register(CRT_MEMSET, mem_set);
                e.register(MEM_UTIL_COPY, mem_copy);
                e.register(STRING_TO_INT, to_int);
                e.register(STRING_PTR_CONSTRUCTOR, clear_word);
                e.register(STRING_PTR_ASSIGN, string_ptr_assign);
                e.register(STRING_PTR_SET, string_ptr_set);
                e.register(STRING_BUF_CONSTRUCTOR, store_first_word);
                for (address, text) in STRINGS {
                    e.mem.set_cstr(*address, text.as_bytes());
                }
                e.mem.write(PLATFORM_LAYOUT_RULES, &[1, 2, 3, 4]);
                install_singletons(e);
                let registry = object_with_slots(e, &[(0x10, CLASS_REGISTRY_LOOKUP)]);
                e.register(CLASS_REGISTRY_LOOKUP, |_, _| answer(0xc1a5));
                e.register_double(REGISTRIES_SLOTS + 0x10, move |_, _| answer(registry));
                e.register(DATA_CLASS_GET_NAME, |_, _| answer(0x4e4e));
                e.register_double(DATA_OBJECT_GET_HANDLE, move |e, a| {
                    e.mem.set_u32(a[1], 0xabc);
                    e.mem.set_u32(a[1] + 4, handle_class);
                    Ret::default()
                });
                e.register(LISTENER_CALLBACK, callback);
                let forwarded = object_with_slots(e, &[(0xc, LISTENER_CALLBACK)]);
                let listener = e.mem.alloc(0x10);
                e.mem.set_u32(listener + 8, forwarded);
                e.mem.set_u32(listener + 0xc, 0x77+case.word(0));

                e.register(WORLD_WRAP_OBJECT, |_, a| answer(a[1]));
                let (out, input) = (e.mem.alloc(4), e.mem.alloc(4));
                args![listener, out, input].to_vec()
            })
            .goes_by_address(&[0x00db_a980,0x00db_a850,0x00db_a680,0x00db_a810,0x00d4_93e0,0x00db_a660]).run()
            .assert_same();
    }
}
mod hkserializeutil_dispatch {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::serialization_and_statistics::hkserializeutil_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const APPLY_PATCHES: u32 = 0x00db_a0d0;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const CLASS_GET_DESCRIBED_VERSION: u32 = 0x00d4_7120;

    const CRT_MEMSET: u32 = 0x00ec_61c0;

    const CURRENT_CONTENTS_VERSION: u32 = 0x010c_f830;

    const CURRENT_VERSION: u32 = 0x00dc_0fb0;

    const DATA_CLASS_DESTRUCTOR: u32 = 0x00db_a660;

    const DATA_CLASS_GET_NAME: u32 = 0x00db_a680;

    const DATA_OBJECT_CONSTRUCTOR: u32 = 0x00db_a760;

    const DATA_OBJECT_COPY_CONSTRUCTOR: u32 = 0x00db_a780;

    const DATA_OBJECT_DESTRUCTOR: u32 = 0x00db_a7f0;

    const DATA_OBJECT_GET_CLASS: u32 = 0x00db_a850;

    const DATA_OBJECT_GET_HANDLE: u32 = 0x00db_a810;

    const DATA_OBJECT_IS_NULL: u32 = 0x00db_a980;

    const DICT_CONSTRUCTOR: u32 = 0x00dc_8030;

    const DICT_DESTRUCTOR: u32 = 0x00dc_8080;

    const DICT_GET_CONTENTS: u32 = 0x00dc_72a0;

    const ISTREAM_CONSTRUCTOR: u32 = 0x00dc_c6a0;

    const ISTREAM_DESTRUCTOR: u32 = 0x00dc_c160;

    const KEY_CLASS_VERSION: u32 = 0x010c_fa58;

    const KEY_CONTENTS_VERSION: u32 = 0x010c_fa48;

    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1cb0;

    const MEMORY_COMPARE: u32 = 0x00cb_1290;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEMORY_SET: u32 = 0x00cb_1280;

    const MEM_UTIL_COPY: u32 = 0x00d2_caa0;

    const MEM_UTIL_SET: u32 = 0x00d2_cab0;

    const MESSAGE_STREAM_NOT_OK: u32 = 0x010c_fab8;

    const MESSAGE_STREAM_NULL: u32 = 0x010c_facc;

    const MESSAGE_UNABLE_TO_DETECT: u32 = 0x010c_fa94;

    const MESSAGE_WRONG_PLATFORM: u32 = 0x010c_f9d8;

    const NATIVE_PACKFILE_LOAD: u32 = 0x00dc_0cd0;

    const PATCH_MANAGER_GET_UID: u32 = 0x00db_7dd0;

    const PLATFORM_LAYOUT_RULES: u32 = 0x011b_7b88;

    const RECOMPUTE_PATCH_DEPENDENCIES: u32 = 0x00db_8670;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const STRING_BUF_CONSTRUCTOR: u32 = 0x00d6_1a50;

    const STRING_CHR: u32 = 0x00cb_1140;

    const STRING_COMPARE: u32 = 0x00cb_0fa0;

    const STRING_LEN: u32 = 0x00cb_10d0;

    const STRING_MAP_CONSTRUCTOR: u32 = 0x00d8_7790;

    const STRING_MAP_DESTRUCTOR: u32 = 0x00d8_77d0;

    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;

    const STRING_PTR_CONSTRUCTOR: u32 = 0x00cb_0a60;

    const STRING_PTR_DESTRUCTOR: u32 = 0x00cb_0c00;

    const STRING_PTR_PRINTF: u32 = 0x00cb_0c70;

    const STRING_PTR_SET: u32 = 0x00cb_0c50;

    const STRING_STR: u32 = 0x00cb_1130;

    const STRING_TO_INT: u32 = 0x00cb_10f0;

    const TAGFILE_READER_CONSTRUCTOR: u32 = 0x00dc_5d30;

    const TAGFILE_READER_DETECT_FORMAT: u32 = 0x00dc_ca60;

    const TAGFILE_READER_LOAD: u32 = 0x00dc_5d50;

    const TAG_PACKFILE_OPEN: u32 = 0x010c_fa68;

    const TAG_PACKFILE_OPEN_CLOSE: u32 = 0x010c_fa74;

    const TAG_PACKFILE_OPEN_SPACE: u32 = 0x010c_fa84;

    const TO_OBJECT_WITH_REGISTRY: u32 = 0x00dc_32c0;

    const TO_RESOURCE_WITH_REGISTRY: u32 = 0x00dc_3300;

    const TYPE_INFO_REGISTRY_MERGE: u32 = 0x00d4_7970;

    const VERSION_3_0_0: u32 = 0x010c_fa28;

    const VERSION_3_1_0: u32 = 0x010c_fa3c;

    const VERSION_ERROR: u32 = 0x010c_fa34;

    const WORLD_CONSTRUCTOR: u32 = 0x00db_b360;

    const WORLD_DESTRUCTOR: u32 = 0x00db_b3f0;

    const WORLD_GET_CONTENTS: u32 = 0x00db_b620;

    const WORLD_SET_CLASS_REGISTRY: u32 = 0x00db_b490;

    const WORLD_SET_CONTENTS: u32 = 0x00db_b730;

    const WORLD_WRAP_OBJECT: u32 = 0x00db_b4f0;

    const EXTERNAL: &[u32] = &[
        MEMORY_ROUTER,
        STRING_PTR_CONSTRUCTOR,
        STRING_PTR_DESTRUCTOR,
        STRING_PTR_ASSIGN,
        STRING_PTR_SET,
        STRING_PTR_PRINTF,
        STRING_STR,
        STRING_LEN,
        STRING_CHR,
        STRING_COMPARE,
        MEMORY_COMPARE,
        MEMORY_SET,
        STRING_TO_INT,
        MEM_UTIL_SET,
        MEM_UTIL_COPY,
        CRT_MEMSET,
        STRING_BUF_CONSTRUCTOR,
        ARRAY_RESERVE,
        REMOVE_REFERENCE,
        STRING_MAP_CONSTRUCTOR,
        STRING_MAP_DESTRUCTOR,
        TYPE_INFO_REGISTRY_MERGE,
        CURRENT_VERSION,
        NATIVE_PACKFILE_LOAD,
        TAGFILE_READER_CONSTRUCTOR,
        TAGFILE_READER_LOAD,
        TAGFILE_READER_DETECT_FORMAT,
        WORLD_CONSTRUCTOR,
        WORLD_DESTRUCTOR,
        WORLD_SET_CONTENTS,
        WORLD_GET_CONTENTS,
        WORLD_SET_CLASS_REGISTRY,
        WORLD_WRAP_OBJECT,
        DICT_CONSTRUCTOR,
        DICT_DESTRUCTOR,
        DICT_GET_CONTENTS,
        DATA_OBJECT_CONSTRUCTOR,
        DATA_OBJECT_COPY_CONSTRUCTOR,
        DATA_OBJECT_DESTRUCTOR,
        DATA_OBJECT_IS_NULL,
        DATA_OBJECT_GET_CLASS,
        DATA_OBJECT_GET_HANDLE,
        DATA_CLASS_DESTRUCTOR,
        DATA_CLASS_GET_NAME,
        TO_OBJECT_WITH_REGISTRY,
        TO_RESOURCE_WITH_REGISTRY,
        CLASS_GET_DESCRIBED_VERSION,
        RECOMPUTE_PATCH_DEPENDENCIES,
        PATCH_MANAGER_GET_UID,
        APPLY_PATCHES,
        MAP_GET_WITH_DEFAULT,
        ISTREAM_CONSTRUCTOR,
        ISTREAM_DESTRUCTOR,
    ];

    const STRINGS: &[(u32, &str)] = &[
        (VERSION_3_0_0, "Havok-3.0.0"),
        (VERSION_3_1_0, "Havok-3.1.0"),
        (VERSION_ERROR, "error"),
        (KEY_CLASS_VERSION, "classversion"),
        (KEY_CONTENTS_VERSION, "contentsversion"),
        (TAG_PACKFILE_OPEN, "<hkpackfile"),
        (TAG_PACKFILE_OPEN_SPACE, "<hkpackfile "),
        (TAG_PACKFILE_OPEN_CLOSE, "<hkpackfile>"),
        (CURRENT_CONTENTS_VERSION, "Havok-7.1.0-r1"),
        (
            MESSAGE_UNABLE_TO_DETECT,
            "Unable to detect format from stream",
        ),
        (MESSAGE_STREAM_NOT_OK, "Stream is not ok"),
        (MESSAGE_STREAM_NULL, "Stream pointer is null"),
        (MESSAGE_WRONG_PLATFORM, "Wrong platform for packfile"),
    ];

    fn clear_word(e: &mut Engine, a: &[u32]) -> Ret {
        e.mem.set_u32(a[0], 0);
        answer(a[0])
    }

    fn mem_cmp(e: &mut Engine, a: &[u32]) -> Ret {
        let (x, y) = (e.mem.bytes(a[0], a[2]), e.mem.bytes(a[1], a[2]));
        answer(u32::from(x != y))
    }

    fn mem_copy(e: &mut Engine, a: &[u32]) -> Ret {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        answer(a[0])
    }

    fn mem_set(e: &mut Engine, a: &[u32]) -> Ret {
        e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
        answer(a[0])
    }

    fn store_first_word(e: &mut Engine, a: &[u32]) -> Ret {
        e.mem.set_u32(a[0], a[1]);
        answer(a[0])
    }

    fn str_chr(e: &mut Engine, a: &[u32]) -> Ret {
        let text = e.mem.cstr(a[0]);
        let at = text.iter().position(|c| u32::from(*c) == a[1]);
        answer(at.map_or(0, |i| a[0] + i as u32))
    }

    fn str_cmp(e: &mut Engine, a: &[u32]) -> Ret {
        answer(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
    }

    fn str_len(e: &mut Engine, a: &[u32]) -> Ret {
        answer(e.mem.cstr(a[0]).len() as u32)
    }

    fn str_str(e: &mut Engine, a: &[u32]) -> Ret {
        let haystack = e.mem.cstr(a[0]);
        let needle = e.mem.cstr(a[1]);
        let at = haystack
            .windows(needle.len())
            .position(|window| window == needle.as_slice());
        answer(at.map_or(0, |i| a[0] + i as u32))
    }

    fn string_ptr_assign(e: &mut Engine, a: &[u32]) -> Ret {
        if a[1] == 0 {
            e.mem.set_u32(a[0], 0);
        } else {
            let text = e.mem.cstr(a[1]);
            let copy = e.mem.alloc(text.len() as u32 + 1);
            e.mem.set_cstr(copy, &text);
            e.mem.set_u32(a[0], copy | 1);
        }
        Ret::default()
    }

    fn string_ptr_set(e: &mut Engine, a: &[u32]) -> Ret {
        let text = e.mem.bytes(a[1], a[2]);
        let copy = e.mem.alloc(a[2] + 1);
        e.mem.set_cstr(copy, &text);
        e.mem.set_u32(a[0], copy | 1);
        Ret::default()
    }

    fn to_int(e: &mut Engine, a: &[u32]) -> Ret {
        let text = String::from_utf8(e.mem.cstr(a[0])).unwrap();
        answer(text.trim().parse::<i32>().map_or(a[1], |n| n as u32))
    }

    fn zero(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }

    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for (slot, target) in slots {
            e.mem.set_u32(vtable + slot, *target);
        }
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, vtable);
        object
    }

    const TAGFILE_WRITER_SAVE_SLOT: u32 = TAGFILE_WRITER_VTABLE + 0xc;

    const TAGFILE_WRITER_VTABLE: u32 = 0x010c_f9c8;

    const SAVE_DOUBLE: u32 = 0x0a50_0000;

    fn install_router(e: &mut Engine) -> Frees {
        let frees: Frees = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&frees);
        e.register_double(ALLOCATOR_FREE, move |_, a| {
            log.borrow_mut().push([a[1], a[2]]);
            Ret::default()
        });
        let allocator = object_with_slots(e, &[(0x10, ALLOCATOR_FREE)]);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0xc, allocator);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| answer(router));
        frees
    }

    const ALLOCATOR_FREE: u32 = 0x0a60_0010;

    type Frees = Rc<RefCell<Vec<[u32; 2]>>>;

    fn next_frame(e: &mut Engine, size: u32) -> u32 {
        e.next_stack_local(size)
    }

    fn registry_knowing(e: &mut Engine, known: &'static [(u32, u32)]) -> u32 {
        e.register_double(CLASS_REGISTRY_LOOKUP, move |_, a| {
            answer(known.iter().find(|k| k.0 == a[1]).map_or(0, |k| k.1))
        });
        e.register(CLASS_GET_DESCRIBED_VERSION, |_, a| answer(a[0] - 0x1000));
        object_with_slots(e, &[(0x10, CLASS_REGISTRY_LOOKUP)])
    }

    fn world_with_classes(e: &mut Engine, classes: &[(u32, u32)]) -> u32 {
        for (i, (name, version)) in classes.iter().enumerate() {
            let base = CLASS_OBJECT_SLOTS + 0x100 * i as u32;
            let (name, version) = (*name, *version);
            e.register_double(base + 8, move |_, _| answer(name));
            e.register_double(base + 0xc, move |_, _| answer(version));
        }
        let objects: Vec<u32> = (0..classes.len() as u32)
            .map(|i| {
                let base = CLASS_OBJECT_SLOTS + 0x100 * i;
                object_with_slots(e, &[(8, base + 8), (0xc, base + 0xc)])
            })
            .collect();
        let count = objects.len() as u32;
        e.register_double(WORLD_SLOTS + 0x20, move |e, a| {
            let data = e.mem.alloc(4 * count.max(1));
            for (i, object) in objects.iter().enumerate() {
                e.mem.set_u32(data + 4 * i as u32, *object);
            }
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 4, count);
            e.mem.set_u32(a[1] + 8, 4);
            Ret::default()
        });
        object_with_slots(e, &[(0x20, WORLD_SLOTS + 0x20)])
    }

    const CLASS_OBJECT_SLOTS: u32 = 0x0aa0_0000;

    const CLASS_REGISTRY_LOOKUP: u32 = 0x0a40_0010;

    const WORLD_SLOTS: u32 = 0x0a90_0000;

    #[test]
    fn saves_through_the_writer_vtable_word() {
        Diff::new(entry!(0x00d4_8560, hkserializeutil_dispatch::saves_through_the_writer_vtable_word(u32, u32, u32) -> u32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x010c_f000, 0x1000);
                e.map(0x011b_7000, 0x1000);
                e.map(0x0126_8000, 0x2000);
                for address in EXTERNAL {
                    e.register(*address, zero);
                }
                e.register(STRING_STR, str_str);
                e.register(STRING_LEN, str_len);
                e.register(STRING_CHR, str_chr);
                e.register(STRING_COMPARE, str_cmp);
                e.register(MEMORY_COMPARE, mem_cmp);
                e.register(MEMORY_SET, mem_set);
                e.register(MEM_UTIL_SET, mem_set);
                e.register(CRT_MEMSET, mem_set);
                e.register(MEM_UTIL_COPY, mem_copy);
                e.register(STRING_TO_INT, to_int);
                e.register(STRING_PTR_CONSTRUCTOR, clear_word);
                e.register(STRING_PTR_ASSIGN, string_ptr_assign);
                e.register(STRING_PTR_SET, string_ptr_set);
                e.register(STRING_BUF_CONSTRUCTOR, store_first_word);
                for (address, text) in STRINGS {
                    e.mem.set_cstr(*address, text.as_bytes());
                }
                e.mem.write(PLATFORM_LAYOUT_RULES, &[1, 2, 3, 4]);

                e.mem.set_u32(TAGFILE_WRITER_SAVE_SLOT, SAVE_DOUBLE);
                let writers: Rc<RefCell<Vec<(u32, u32, u16)>>> = Rc::new(RefCell::new(Vec::new()));
                let seen = Rc::clone(&writers);
                e.register_double(SAVE_DOUBLE, move |e, a| {
                    seen.borrow_mut()
                        .push((a[0], e.mem.u32(a[0]), e.mem.u16(a[0] + 6)));
                    answer(a[1] + a[2] + a[3])
                });

                args![0u32, 0x20u32, 0x30u32+case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }

    #[test]
    fn check_tagfile_world() {
        Diff::new(entry!(0x00d4_8950, hkserializeutil_dispatch::check_tagfile_world(u32, u32, u32, u32) -> u32))

            .goes_by_address(&[0x00d4_7120,0x00c8_5750, 0x00db_8670]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x010c_f000, 0x1000);
                e.map(0x011b_7000, 0x1000);
                e.map(0x0126_8000, 0x2000);
                for address in EXTERNAL {
                    e.register(*address, zero);
                }
                e.register(STRING_STR, str_str);
                e.register(STRING_LEN, str_len);
                e.register(STRING_CHR, str_chr);
                e.register(STRING_COMPARE, str_cmp);
                e.register(MEMORY_COMPARE, mem_cmp);
                e.register(MEMORY_SET, mem_set);
                e.register(MEM_UTIL_SET, mem_set);
                e.register(CRT_MEMSET, mem_set);
                e.register(MEM_UTIL_COPY, mem_copy);
                e.register(STRING_TO_INT, to_int);
                e.register(STRING_PTR_CONSTRUCTOR, clear_word);
                e.register(STRING_PTR_ASSIGN, string_ptr_assign);
                e.register(STRING_PTR_SET, string_ptr_set);
                e.register(STRING_BUF_CONSTRUCTOR, store_first_word);
                for (address, text) in STRINGS {
                    e.mem.set_cstr(*address, text.as_bytes());
                }
                e.mem.write(PLATFORM_LAYOUT_RULES, &[1, 2, 3, 4]);

                let _frees = install_router(e);

                let world = world_with_classes(e, &[(0x10, 5), (0x20, 6)]);
                let registry = registry_knowing(e, &[(0x10, 0x1005), (0x20, 0x1005)]);
                e.register(PATCH_MANAGER_GET_UID, |_, a| Ret {
                    eax: a[1],
                    edx: a[2],
                    ..Ret::default()
                });
                e.register(MAP_GET_WITH_DEFAULT, |_, a| {
                    answer(if a[1] == 0x20 { 7 } else { 0xffff_ffff })
                });
                let err = e.mem.alloc(8);

                let _frame = next_frame(e, 0x1c);
                args![world, err, 0x7002u32+case.word(0), registry].to_vec()
            })
            .goes_by_address(&[0x00cb_1cb0])
            .run()
            .assert_same();
    }

    #[test]
    fn hk_structure_layout_layout_rules_operator() {
        Diff::new(entry!(0x00d4_93a0, hkserializeutil_dispatch::hk_structure_layout_layout_rules_operator(u32, u32, u32) -> u32))

            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4])]).setup(|e,case| {
                e.map(0x010c_f000, 0x1000);
                e.map(0x011b_7000, 0x1000);
                e.map(0x0126_8000, 0x2000);
                for address in EXTERNAL {
                    e.register(*address, zero);
                }
                e.register(STRING_STR, str_str);
                e.register(STRING_LEN, str_len);
                e.register(STRING_CHR, str_chr);
                e.register(STRING_COMPARE, str_cmp);
                e.register(MEMORY_COMPARE, mem_cmp);
                e.register(MEMORY_SET, mem_set);
                e.register(MEM_UTIL_SET, mem_set);
                e.register(CRT_MEMSET, mem_set);
                e.register(MEM_UTIL_COPY, mem_copy);
                e.register(STRING_TO_INT, to_int);
                e.register(STRING_PTR_CONSTRUCTOR, clear_word);
                e.register(STRING_PTR_ASSIGN, string_ptr_assign);
                e.register(STRING_PTR_SET, string_ptr_set);
                e.register(STRING_BUF_CONSTRUCTOR, store_first_word);
                for (address, text) in STRINGS {
                    e.mem.set_cstr(*address, text.as_bytes());
                }
                e.mem.write(PLATFORM_LAYOUT_RULES, &[1, 2, 3, 4]);

                let (a, b, out) = (e.mem.alloc(8), e.mem.alloc(8), e.mem.alloc(4));
                e.mem.write(a, &[1, 2, 3, 4]);
                let mut rhs = [1u8, 2, 3, 4];
                if case.word(0) > 0 {
                    rhs[(case.word(0) - 1) as usize] ^= 1;
                }
                e.mem.write(b, &rhs);
                args![a, out, b].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkserverprocesshandler_dispatch {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::serialization_and_statistics::hkserverprocesshandler_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const FREE: u32 = 0x0040_1030;

    const IARCHIVE_IS_OK: u32 = 0x00dd_90e0;

    const IARCHIVE_READ_ARRAY_GENERIC: u32 = 0x00dd_8fe0;

    const INPUT_OBJECT_CONSTRUCTOR: u32 = 0x00dd_abe0;

    const MAP_CLEANUP: u32 = 0x00a2_9680;

    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;

    const MAP_RESERVE: u32 = 0x00cb_1fe0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const OARCHIVE_IS_OK: u32 = 0x00d6_07e0;

    const OARCHIVE_WRITE_16: u32 = 0x00d6_0920;

    const OARCHIVE_WRITE_32: u32 = 0x00d6_0940;

    const OARCHIVE_WRITE_BYTE: u32 = 0x00d6_05d0;

    const OARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;

    const OUTPUT_OBJECT_CONSTRUCTOR: u32 = 0x00dd_a6e0;

    const REGISTRY_MAKE_PROCESS: u32 = 0x00dd_92f0;

    const ROUTER_CONSUME_COMMANDS: u32 = 0x00dd_9660;

    const ROUTER_OBJECT_CONSTRUCTOR: u32 = 0x00dd_9cc0;

    const ROUTER_REGISTER: u32 = 0x00dd_9600;

    const ROUTER_UNREGISTER: u32 = 0x00dd_95b0;

    const STRING_LEN: u32 = 0x00cb_10d0;

    const EXTERNAL: &[u32] = &[
        MEMORY_ROUTER,
        OARCHIVE_WRITE_32,
        OARCHIVE_WRITE_16,
        OARCHIVE_WRITE_RAW,
        OARCHIVE_WRITE_BYTE,
        OARCHIVE_IS_OK,
        IARCHIVE_READ_ARRAY_GENERIC,
        IARCHIVE_IS_OK,
        STRING_LEN,
        FREE,
        MAP_CLEAR_AND_DEALLOCATE,
        MAP_CLEANUP,
        MAP_RESERVE,
        ROUTER_REGISTER,
        ROUTER_UNREGISTER,
        ROUTER_CONSUME_COMMANDS,
        REGISTRY_MAKE_PROCESS,
        ARRAY_RESERVE_MORE,
        INPUT_OBJECT_CONSTRUCTOR,
        OUTPUT_OBJECT_CONSTRUCTOR,
        ROUTER_OBJECT_CONSTRUCTOR,
    ];

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn handler_with_processes(e: &mut Engine, ids: &[u32], log: &Log) -> u32 {
        let this = e.mem.alloc(0x60);
        let data = e.mem.alloc(4 * ids.len().max(1) as u32);
        for (i, id) in ids.iter().enumerate() {
            let p = process(e, *id, log);
            e.mem.set_u32(data + 4 * i as u32, p);
        }
        e.mem.set_u32(this + 0x38, data);
        e.mem.set_u32(this + 0x3c, ids.len() as u32);
        e.mem.set_u32(this + 0x40, 8);
        this
    }

    fn process(e: &mut Engine, id: u32, log: &Log) -> u32 {
        let base = 0x0b20_0000 + 0x100 * id;
        e.register_double(base + 4, move |_, _| answer(id));
        let l = Rc::clone(log);
        e.register_double(base + 0x18, move |_, a| {
            l.borrow_mut().push((id, a[1..].to_vec()));
            Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(base, move |_, a| {
            l.borrow_mut().push((0x1000 + id, a[1..].to_vec()));
            Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(base + 0x14, move |_, _| {
            l.borrow_mut().push((0x2000 + id, vec![]));
            Ret::default()
        });
        object_with_slots(
            e,
            &[
                (0, base),
                (4, base + 4),
                (0x14, base + 0x14),
                (0x18, base + 0x18),
            ],
        )
    }

    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for (slot, target) in slots {
            e.mem.set_u32(vtable + slot, *target);
        }
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, vtable);
        object
    }

    #[test]
    fn finds_the_index_of_a_process_by_id() {
        Diff::new(entry!(0x00d6_0d40, hkserverprocesshandler_dispatch::finds_the_index_of_a_process_by_id(u32, u32) -> i32))

            .allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0126_9000, 0x1000);
                for address in EXTERNAL {
                    e.register(*address, |_, _| Ret::default());
                }

                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let this = handler_with_processes(e, &[10, 20, 30], &log);
                args![this, 10u32+case.word(0)].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkstacktracer_dispatch {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::serialization_and_statistics::hkstacktracer_dispatch;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    fn insert(e: &mut Engine, tree: u32, frames: &[u32]) -> i32 {
        let block = e.mem.alloc(4 * frames.len().max(1) as u32);
        for (i, frame) in frames.iter().enumerate() {
            e.mem.set_u32(block + 4 * i as u32, *frame);
        }
        e.call(0x00da_2bd0, &args![tree, block, frames.len() as u32])
            .i32()
    }

    fn install_reserves(e: &mut Engine) {
        e.register(ARRAY_RESERVE, |e, a| {
            let (array, count) = (a[1], a[2]);
            let data = e.mem.alloc(count * 0x10);
            let size = e.mem.u32(array + 4);
            if size > 0 {
                let old = e.mem.u32(array);
                let kept = e.mem.bytes(old, size * 0x10);
                e.mem.write(data, &kept);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, count);
            Ret::default()
        });
        e.register(ARRAY_RESERVE_MORE, |e, a| {
            let array = a[1];
            let size = e.mem.u32(array + 4);
            let count = (size * 2).max(1);
            let data = e.mem.alloc(count * 0x10);
            if size > 0 {
                let old = e.mem.u32(array);
                let kept = e.mem.bytes(old, size * 0x10);
                e.mem.write(data, &kept);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, count);
            Ret::default()
        });
    }

    fn tree(e: &mut Engine) -> u32 {
        let tree = e.mem.alloc(0x10);
        e.mem.set_u32(tree + 8, 0x8000_0000);
        e.mem.set_u32(tree + 0xc, 0x7777);
        tree
    }

    #[test]
    fn hk_stack_tracer_call_tree_get_call_stack() {
        Diff::new(entry!(0x00da_2b50, hkstacktracer_dispatch::hk_stack_tracer_call_tree_get_call_stack(Ptr, i32, u32, i32) -> i32))

            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])]).setup(|e,case| {
                install_reserves(e);
                let tree = tree(e);

                assert_eq!(insert(e, tree, &[0xa3, 0xa2, 0xa1]), 3);
                let buffer = e.mem.alloc(16);
                let max = [10i32, 9, 2, 0][case.word(0) as usize];
                args![tree, 3i32, buffer, max].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkstatisticsprocess_dispatch {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::serialization_and_statistics::hkstatisticsprocess_dispatch;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const ARRAY_STREAM_WRITER_CONSTRUCTOR: u32 = 0x00cc_06f0;

    const ARRAY_STREAM_WRITER_DESTRUCTOR: u32 = 0x00cc_0780;

    const CONSTRUCTOR_FRAME_SIZE: u32 = 0x5c;

    const FRAME_INFO_CONSTRUCTOR: u32 = 0x00e0_c320;

    const GET_TICKS_PER_SECOND: u32 = 0x00d6_0580;

    const LAYOUT_RULES_COPY: u32 = 0x00dc_1680;

    const MAP_CLEANUP: u32 = 0x00a2_9680;

    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;

    const MAP_RESERVE: u32 = 0x00cb_1fe0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const OARCHIVE_WRITE_32: u32 = 0x00d6_0940;

    const OARCHIVE_WRITE_32U: u32 = 0x00d6_0960;

    const OARCHIVE_WRITE_BYTE: u32 = 0x00d6_05d0;

    const OARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;

    const PROCESS_FACTORY_REGISTER: u32 = 0x00dd_9380;

    const READ_MONITOR_RANGE: u32 = 0x00e0_cd20;

    const STRING_MAP_ARRAY_CONSTRUCTOR: u32 = 0x00e0_f6e0;

    const STRING_MAP_DESTRUCTOR: u32 = 0x00dd_c870;

    const STRING_MAP_ELEMENT_CONSTRUCTOR: u32 = 0x00e0_bf20;

    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;

    const STRING_PTR_DESTRUCTOR: u32 = 0x00cb_0c00;

    const THOUSAND: u32 = 0x0101_7b70;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const WRITE_OBJECT: u32 = 0x00e0_bd40;

    const ALLOCATE_SLOT: u32 = 0x0f00_000c;

    const FREE_SLOT: u32 = 0x0f00_0010;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    fn array_of_words(e: &mut Engine, words: &[u32]) -> u32 {
        let array = e.mem.alloc(12);
        let data = e.mem.alloc(4 * words.len().max(1) as u32);
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *word);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, words.len() as u32);
        e.mem.set_u32(array + 8, 0x8000_0000 | words.len() as u32);
        array
    }

    fn logging(e: &mut Engine, log: &Log, address: u32, result: u32) {
        let l = Rc::clone(log);
        e.register_double(address, move |_, a| {
            l.borrow_mut().push((address, a.to_vec()));
            answer(result)
        });
    }

    #[test]
    fn hk_statistics_process_hk_statistics_process() {
        Diff::new(entry!(0x00dd_bf00, hkstatisticsprocess_dispatch::hk_statistics_process_hk_statistics_process(Ptr, u32) -> Ptr))

            .goes_by_address(&[0x00e0_c320,0x00d6_0580,0x00cc_06f0,0x00cc_0780,0x00c8_5750, 0x00dc_1680]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0101_7000, 0x1000);
                e.map(0x0126_8000, 0x2000);
                e.mem.set_f64(THOUSAND, 1000.0);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let l = Rc::clone(&log);
                e.register_double(ALLOCATE_SLOT, move |e, a| {
                    let requested = e.mem.u32(a[1]);
                    l.borrow_mut().push((ALLOCATE_SLOT, vec![requested]));
                    e.mem.set_u32(a[1], requested + 4);
                    answer(e.mem.alloc(requested + 4))
                });
                let l = Rc::clone(&log);
                e.register_double(FREE_SLOT, move |_, a| {
                    l.borrow_mut().push((FREE_SLOT, a[1..].to_vec()));
                    Ret::default()
                });
                let vtable = e.mem.alloc(0x40);
                e.mem.set_u32(vtable + 0xc, ALLOCATE_SLOT);
                e.mem.set_u32(vtable + 0x10, FREE_SLOT);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| answer(router));

                let l = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                    l.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                    let (array, element_size) = (a[1], a[2]);
                    let size = e.mem.u32(array + 4);
                    let capacity = (size * 2).max(1);
                    let data = e.mem.alloc(capacity * element_size);
                    if size > 0 {
                        let old = e.mem.u32(array);
                        let kept = e.mem.bytes(old, size * element_size);
                        e.mem.write(data, &kept);
                    }
                    e.mem.set_u32(array, data);
                    e.mem.set_u32(array + 8, capacity);
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(STRING_MAP_ARRAY_CONSTRUCTOR, move |e, a| {
                    l.borrow_mut()
                        .push((STRING_MAP_ARRAY_CONSTRUCTOR, a.to_vec()));
                    e.mem.set_u32(a[0], 0);
                    e.mem.set_u32(a[0] + 4, 0);
                    e.mem.set_u32(a[0] + 8, 0x8000_0000);
                    answer(a[0])
                });
                for address in [
                    FRAME_INFO_CONSTRUCTOR,
                    GET_TICKS_PER_SECOND,
                    ARRAY_STREAM_WRITER_CONSTRUCTOR,
                    ARRAY_STREAM_WRITER_DESTRUCTOR,
                    LAYOUT_RULES_COPY,
                    WRITE_OBJECT,
                    ARRAY_RESERVE,
                    MAP_RESERVE,
                    MAP_CLEAR_AND_DEALLOCATE,
                    MAP_CLEANUP,
                    STRING_MAP_ELEMENT_CONSTRUCTOR,
                    READ_MONITOR_RANGE,
                    STRING_PTR_ASSIGN,
                    STRING_PTR_DESTRUCTOR,
                    STRING_MAP_DESTRUCTOR,
                    OARCHIVE_WRITE_32U,
                    OARCHIVE_WRITE_32,
                    OARCHIVE_WRITE_RAW,
                    OARCHIVE_WRITE_BYTE,
                    PROCESS_FACTORY_REGISTER,
                    TLS_GET_VALUE,
                ] {
                    logging(e, &log, address, 0);
                }
                let this = e.mem.alloc(0x50);
                let source = array_of_words(e, &[5+case.word(0)]);

                let _frame = e.next_stack_local(CONSTRUCTOR_FRAME_SIZE);
                args![this, source].to_vec()
            })
            .goes_by_address(&[0x00e0_bd40])
            .run()
            .assert_same();
    }

    #[test]
    fn destructor_body_frees_owned_arrays_and_restores_the_base_vtables() {
        Diff::new(entry!(0x00dd_c0b0, hkstatisticsprocess_dispatch::destructor_body_frees_owned_arrays_and_restores_the_base_vtables(Ptr)))

            .goes_by_address(&[0x00c8_5750]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0101_7000, 0x1000);
                e.map(0x0126_8000, 0x2000);
                e.mem.set_f64(THOUSAND, 1000.0);
                let log: Log = Rc::new(RefCell::new(Vec::new()));
                let l = Rc::clone(&log);
                e.register_double(ALLOCATE_SLOT, move |e, a| {
                    let requested = e.mem.u32(a[1]);
                    l.borrow_mut().push((ALLOCATE_SLOT, vec![requested]));
                    e.mem.set_u32(a[1], requested + 4);
                    answer(e.mem.alloc(requested + 4))
                });
                let l = Rc::clone(&log);
                e.register_double(FREE_SLOT, move |_, a| {
                    l.borrow_mut().push((FREE_SLOT, a[1..].to_vec()));
                    Ret::default()
                });
                let vtable = e.mem.alloc(0x40);
                e.mem.set_u32(vtable + 0xc, ALLOCATE_SLOT);
                e.mem.set_u32(vtable + 0x10, FREE_SLOT);
                let allocator = e.mem.alloc(0x10);
                e.mem.set_u32(allocator, vtable);
                let router = e.mem.alloc(0x20);
                e.mem.set_u32(router + 0x10, allocator);
                e.register_double(MEMORY_ROUTER, move |_, _| answer(router));

                let l = Rc::clone(&log);
                e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                    l.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                    let (array, element_size) = (a[1], a[2]);
                    let size = e.mem.u32(array + 4);
                    let capacity = (size * 2).max(1);
                    let data = e.mem.alloc(capacity * element_size);
                    if size > 0 {
                        let old = e.mem.u32(array);
                        let kept = e.mem.bytes(old, size * element_size);
                        e.mem.write(data, &kept);
                    }
                    e.mem.set_u32(array, data);
                    e.mem.set_u32(array + 8, capacity);
                    Ret::default()
                });
                let l = Rc::clone(&log);
                e.register_double(STRING_MAP_ARRAY_CONSTRUCTOR, move |e, a| {
                    l.borrow_mut()
                        .push((STRING_MAP_ARRAY_CONSTRUCTOR, a.to_vec()));
                    e.mem.set_u32(a[0], 0);
                    e.mem.set_u32(a[0] + 4, 0);
                    e.mem.set_u32(a[0] + 8, 0x8000_0000);
                    answer(a[0])
                });
                for address in [
                    FRAME_INFO_CONSTRUCTOR,
                    GET_TICKS_PER_SECOND,
                    ARRAY_STREAM_WRITER_CONSTRUCTOR,
                    ARRAY_STREAM_WRITER_DESTRUCTOR,
                    LAYOUT_RULES_COPY,
                    WRITE_OBJECT,
                    ARRAY_RESERVE,
                    MAP_RESERVE,
                    MAP_CLEAR_AND_DEALLOCATE,
                    MAP_CLEANUP,
                    STRING_MAP_ELEMENT_CONSTRUCTOR,
                    READ_MONITOR_RANGE,
                    STRING_PTR_ASSIGN,
                    STRING_PTR_DESTRUCTOR,
                    STRING_MAP_DESTRUCTOR,
                    OARCHIVE_WRITE_32U,
                    OARCHIVE_WRITE_32,
                    OARCHIVE_WRITE_RAW,
                    OARCHIVE_WRITE_BYTE,
                    PROCESS_FACTORY_REGISTER,
                    TLS_GET_VALUE,
                ] {
                    logging(e, &log, address, 0);
                }
                let this = e.mem.alloc(0x50);

                e.mem.set_u32(this + 0x38, 0x1111);
                e.mem.set_u32(this + 0x3c, 2);
                e.mem.set_u32(this + 0x40, 6);
                e.mem.set_u32(this + 0x2c, 0x2222);
                e.mem.set_u32(this + 0x30, 5);
                e.mem.set_u32(this + 0x34, 0x8000_0009);
                e.mem.set_u32(this + 0x20, 0x3333);
                e.mem.set_u32(this + 0x24, 1);
                e.mem.set_u32(this + 0x28, 4-case.word(0));
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hksolverallocator_geometry {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::serialization_and_statistics::hksolverallocator_geometry;
    use engine_typed::havok::HAVOK;
    #[test]
    fn hk_solver_allocator_buf_alloc() {
        Diff::new(entry!(0x00d5_e9b0, hksolverallocator_geometry::hk_solver_allocator_buf_alloc(Ptr, u32) -> u32)).family(&HAVOK).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


for slot in [0x00fd_f05c,0x00fd_f100]{e.register_double(slot,|_,_|Ret::default());}
let this=e.mem.alloc(0x130);let storage=e.mem.alloc(0x100);
for (i,w) in (1..=8u32).zip([0x10000,0x20000,0x18000,3,0x100,storage,0,0x8000_0008]){e.mem.set_u32(this+4*i,w);}
let size=0x200+16*case.word(0) as i32;
        let cell = e.mem.alloc(4);
        e.mem.set_i32(cell, size);
args![this, cell].to_vec()
}).run().assert_same();
    }
}
mod hkstacktracer_geometry {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::serialization_and_statistics::hkstacktracer_geometry;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    fn install_reserves(e: &mut Engine) {
        e.register(ARRAY_RESERVE, |e, a| {
            let (array, count) = (a[1], a[2]);
            let data = e.mem.alloc(count * 0x10);
            let size = e.mem.u32(array + 4);
            if size > 0 {
                let old = e.mem.u32(array);
                let kept = e.mem.bytes(old, size * 0x10);
                e.mem.write(data, &kept);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, count);
            Ret::default()
        });
        e.register(ARRAY_RESERVE_MORE, |e, a| {
            let array = a[1];
            let size = e.mem.u32(array + 4);
            let count = (size * 2).max(1);
            let data = e.mem.alloc(count * 0x10);
            if size > 0 {
                let old = e.mem.u32(array);
                let kept = e.mem.bytes(old, size * 0x10);
                e.mem.write(data, &kept);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, count);
            Ret::default()
        });
    }

    fn tree(e: &mut Engine) -> u32 {
        let tree = e.mem.alloc(0x10);
        e.mem.set_u32(tree + 8, 0x8000_0000);
        e.mem.set_u32(tree + 0xc, 0x7777);
        tree
    }

    #[test]
    fn hk_stack_tracer_call_tree_insert_call_stack() {
        Diff::new(entry!(0x00da_2bd0, hkstacktracer_geometry::hk_stack_tracer_call_tree_insert_call_stack(Ptr, u32, i32) -> i32)).max_calls(2000).inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3])]).setup(|e,case|{


        install_reserves(e);
        let tree = tree(e);
        let (frames, depth): (&[u32], i32) = match case.word(0) {
            0 => (&[0xa3, 0xa2, 0xa1], 3),
            1 => (&[0xa3, 0xa2, 0xa1], 2),
            2 => (&[0xa3, 0xa2, 0xa1], 0),
            _ => {
                for existing in [[0xb1u32, 0xa2, 0xa1], [0xc1u32, 0xc2, 0xa1]] {
                    let pre = e.mem.alloc(12);
                    for (i, frame) in existing.iter().enumerate() {
                        e.mem.set_u32(pre + 4 * i as u32, *frame);
                    }
                    e.call(0x00da_2bd0, &args![tree, pre, 3u32]);
                }
                (&[0xd1, 0xa2, 0xa1], 3)
            }
        };

        let block = e.mem.alloc(4 * frames.len().max(1) as u32);
        for (i, frame) in frames.iter().enumerate() {
            e.mem.set_u32(block + 4 * i as u32, *frame);
        }
args![tree, block, depth].to_vec()
}).goes_by_address(&[0x00c9_08c0,0x00c9_0940]).run().assert_same();
    }
}
mod hkserializeutil_link {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::serialization_and_statistics::hkserializeutil_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    const APPLY_PATCHES: u32 = 0x00db_a0d0;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const CLASS_GET_DESCRIBED_VERSION: u32 = 0x00d4_7120;

    const CRT_MEMSET: u32 = 0x00ec_61c0;

    const CURRENT_CONTENTS_VERSION: u32 = 0x010c_f830;

    const CURRENT_VERSION: u32 = 0x00dc_0fb0;

    const DATA_CLASS_DESTRUCTOR: u32 = 0x00db_a660;

    const DATA_CLASS_GET_NAME: u32 = 0x00db_a680;

    const DATA_OBJECT_CONSTRUCTOR: u32 = 0x00db_a760;

    const DATA_OBJECT_COPY_CONSTRUCTOR: u32 = 0x00db_a780;

    const DATA_OBJECT_DESTRUCTOR: u32 = 0x00db_a7f0;

    const DATA_OBJECT_GET_CLASS: u32 = 0x00db_a850;

    const DATA_OBJECT_GET_HANDLE: u32 = 0x00db_a810;

    const DATA_OBJECT_IS_NULL: u32 = 0x00db_a980;

    const DEPRECATED_LOADER_SINGLETON: u32 = 0x0126_9b74;

    const DICT_CONSTRUCTOR: u32 = 0x00dc_8030;

    const DICT_DESTRUCTOR: u32 = 0x00dc_8080;

    const DICT_GET_CONTENTS: u32 = 0x00dc_72a0;

    const ISTREAM_CONSTRUCTOR: u32 = 0x00dc_c6a0;

    const ISTREAM_DESTRUCTOR: u32 = 0x00dc_c160;

    const KEY_CLASS_VERSION: u32 = 0x010c_fa58;

    const KEY_CONTENTS_VERSION: u32 = 0x010c_fa48;

    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1cb0;

    const MEMORY_COMPARE: u32 = 0x00cb_1290;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEMORY_SET: u32 = 0x00cb_1280;

    const MEM_UTIL_COPY: u32 = 0x00d2_caa0;

    const MEM_UTIL_SET: u32 = 0x00d2_cab0;

    const MESSAGE_STREAM_NOT_OK: u32 = 0x010c_fab8;

    const MESSAGE_STREAM_NULL: u32 = 0x010c_facc;

    const MESSAGE_UNABLE_TO_DETECT: u32 = 0x010c_fa94;

    const MESSAGE_WRONG_PLATFORM: u32 = 0x010c_f9d8;

    const NATIVE_PACKFILE_LOAD: u32 = 0x00dc_0cd0;

    const PATCH_MANAGER_GET_UID: u32 = 0x00db_7dd0;

    const PATCH_MANAGER_SINGLETON: u32 = 0x0126_9b70;

    const PLATFORM_LAYOUT_RULES: u32 = 0x011b_7b88;

    const RECOMPUTE_PATCH_DEPENDENCIES: u32 = 0x00db_8670;

    const REGISTRIES_SINGLETON: u32 = 0x0126_8b08;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const STRING_BUF_CONSTRUCTOR: u32 = 0x00d6_1a50;

    const STRING_CHR: u32 = 0x00cb_1140;

    const STRING_COMPARE: u32 = 0x00cb_0fa0;

    const STRING_LEN: u32 = 0x00cb_10d0;

    const STRING_MAP_CONSTRUCTOR: u32 = 0x00d8_7790;

    const STRING_MAP_DESTRUCTOR: u32 = 0x00d8_77d0;

    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;

    const STRING_PTR_CONSTRUCTOR: u32 = 0x00cb_0a60;

    const STRING_PTR_DESTRUCTOR: u32 = 0x00cb_0c00;

    const STRING_PTR_PRINTF: u32 = 0x00cb_0c70;

    const STRING_PTR_SET: u32 = 0x00cb_0c50;

    const STRING_STR: u32 = 0x00cb_1130;

    const STRING_TO_INT: u32 = 0x00cb_10f0;

    const TAGFILE_READER_CONSTRUCTOR: u32 = 0x00dc_5d30;

    const TAGFILE_READER_DETECT_FORMAT: u32 = 0x00dc_ca60;

    const TAGFILE_READER_LOAD: u32 = 0x00dc_5d50;

    const TAG_PACKFILE_OPEN: u32 = 0x010c_fa68;

    const TAG_PACKFILE_OPEN_CLOSE: u32 = 0x010c_fa74;

    const TAG_PACKFILE_OPEN_SPACE: u32 = 0x010c_fa84;

    const TO_OBJECT_WITH_REGISTRY: u32 = 0x00dc_32c0;

    const TO_RESOURCE_WITH_REGISTRY: u32 = 0x00dc_3300;

    const TYPE_INFO_REGISTRY_MERGE: u32 = 0x00d4_7970;

    const VERSION_3_0_0: u32 = 0x010c_fa28;

    const VERSION_3_1_0: u32 = 0x010c_fa3c;

    const VERSION_ERROR: u32 = 0x010c_fa34;

    const WORLD_CONSTRUCTOR: u32 = 0x00db_b360;

    const WORLD_DESTRUCTOR: u32 = 0x00db_b3f0;

    const WORLD_GET_CONTENTS: u32 = 0x00db_b620;

    const WORLD_SET_CLASS_REGISTRY: u32 = 0x00db_b490;

    const WORLD_SET_CONTENTS: u32 = 0x00db_b730;

    const WORLD_WRAP_OBJECT: u32 = 0x00db_b4f0;

    const CLASS_REGISTRY_LOOKUP: u32 = 0x0a40_0010;

    const EXTERNAL: &[u32] = &[
        MEMORY_ROUTER,
        STRING_PTR_CONSTRUCTOR,
        STRING_PTR_DESTRUCTOR,
        STRING_PTR_ASSIGN,
        STRING_PTR_SET,
        STRING_PTR_PRINTF,
        STRING_STR,
        STRING_LEN,
        STRING_CHR,
        STRING_COMPARE,
        MEMORY_COMPARE,
        MEMORY_SET,
        STRING_TO_INT,
        MEM_UTIL_SET,
        MEM_UTIL_COPY,
        CRT_MEMSET,
        STRING_BUF_CONSTRUCTOR,
        ARRAY_RESERVE,
        REMOVE_REFERENCE,
        STRING_MAP_CONSTRUCTOR,
        STRING_MAP_DESTRUCTOR,
        TYPE_INFO_REGISTRY_MERGE,
        CURRENT_VERSION,
        NATIVE_PACKFILE_LOAD,
        TAGFILE_READER_CONSTRUCTOR,
        TAGFILE_READER_LOAD,
        TAGFILE_READER_DETECT_FORMAT,
        WORLD_CONSTRUCTOR,
        WORLD_DESTRUCTOR,
        WORLD_SET_CONTENTS,
        WORLD_GET_CONTENTS,
        WORLD_SET_CLASS_REGISTRY,
        WORLD_WRAP_OBJECT,
        DICT_CONSTRUCTOR,
        DICT_DESTRUCTOR,
        DICT_GET_CONTENTS,
        DATA_OBJECT_CONSTRUCTOR,
        DATA_OBJECT_COPY_CONSTRUCTOR,
        DATA_OBJECT_DESTRUCTOR,
        DATA_OBJECT_IS_NULL,
        DATA_OBJECT_GET_CLASS,
        DATA_OBJECT_GET_HANDLE,
        DATA_CLASS_DESTRUCTOR,
        DATA_CLASS_GET_NAME,
        TO_OBJECT_WITH_REGISTRY,
        TO_RESOURCE_WITH_REGISTRY,
        CLASS_GET_DESCRIBED_VERSION,
        RECOMPUTE_PATCH_DEPENDENCIES,
        PATCH_MANAGER_GET_UID,
        APPLY_PATCHES,
        MAP_GET_WITH_DEFAULT,
        ISTREAM_CONSTRUCTOR,
        ISTREAM_DESTRUCTOR,
    ];

    const RESOURCE_SLOTS: u32 = 0x0a80_0000;

    const STRINGS: &[(u32, &str)] = &[
        (VERSION_3_0_0, "Havok-3.0.0"),
        (VERSION_3_1_0, "Havok-3.1.0"),
        (VERSION_ERROR, "error"),
        (KEY_CLASS_VERSION, "classversion"),
        (KEY_CONTENTS_VERSION, "contentsversion"),
        (TAG_PACKFILE_OPEN, "<hkpackfile"),
        (TAG_PACKFILE_OPEN_SPACE, "<hkpackfile "),
        (TAG_PACKFILE_OPEN_CLOSE, "<hkpackfile>"),
        (CURRENT_CONTENTS_VERSION, "Havok-7.1.0-r1"),
        (
            MESSAGE_UNABLE_TO_DETECT,
            "Unable to detect format from stream",
        ),
        (MESSAGE_STREAM_NOT_OK, "Stream is not ok"),
        (MESSAGE_STREAM_NULL, "Stream pointer is null"),
        (MESSAGE_WRONG_PLATFORM, "Wrong platform for packfile"),
    ];

    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    fn clear_word(e: &mut Engine, a: &[u32]) -> Ret {
        e.mem.set_u32(a[0], 0);
        answer(a[0])
    }

    fn header(e: &mut Engine, format: u32, version: Option<&str>, rules: [u8; 4]) -> u32 {
        let record = e.mem.alloc(0xc);
        e.mem.set_u32(record, format);
        if let Some(version) = version {
            let at = text(e, version);
            e.mem.set_u32(record + 4, at);
        }
        e.mem.write(record + 8, &rules);
        record
    }

    fn install_router(e: &mut Engine) -> Frees {
        let frees: Frees = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&frees);
        e.register_double(ALLOCATOR_FREE, move |_, a| {
            log.borrow_mut().push([a[1], a[2]]);
            Ret::default()
        });
        let allocator = object_with_slots(e, &[(0x10, ALLOCATOR_FREE)]);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0xc, allocator);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| answer(router));
        frees
    }

    fn install_singletons(e: &mut Engine) -> u32 {
        let class_registry = object_with_slots(e, &[(0x10, CLASS_REGISTRY_LOOKUP)]);
        e.register_double(CLASS_REGISTRY_LOOKUP, |_, _| answer(0));
        e.register(REGISTRIES_SLOTS + 0xc, |_, _| answer(0x7001));
        e.register_double(REGISTRIES_SLOTS + 0x10, move |_, _| answer(class_registry));
        let registries = object_with_slots(
            e,
            &[
                (0xc, REGISTRIES_SLOTS + 0xc),
                (0x10, REGISTRIES_SLOTS + 0x10),
            ],
        );
        e.mem.set_u32(REGISTRIES_SINGLETON, registries);
        for slot in [0x10, 0x14, 0x18] {
            e.register_double(DEPRECATED_SLOTS + slot, move |_, _| answer(0xd000 + slot));
        }
        let deprecated = object_with_slots(
            e,
            &[
                (0x10, DEPRECATED_SLOTS + 0x10),
                (0x14, DEPRECATED_SLOTS + 0x14),
                (0x18, DEPRECATED_SLOTS + 0x18),
            ],
        );
        e.mem.set_u32(DEPRECATED_LOADER_SINGLETON, deprecated);
        e.mem.set_u32(PATCH_MANAGER_SINGLETON, 0x7002);
        class_registry
    }

    fn mem_cmp(e: &mut Engine, a: &[u32]) -> Ret {
        let (x, y) = (e.mem.bytes(a[0], a[2]), e.mem.bytes(a[1], a[2]));
        answer(u32::from(x != y))
    }

    fn mem_copy(e: &mut Engine, a: &[u32]) -> Ret {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        answer(a[0])
    }

    fn mem_set(e: &mut Engine, a: &[u32]) -> Ret {
        e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
        answer(a[0])
    }

    fn next_frame(e: &mut Engine, size: u32) -> u32 {
        e.next_stack_local(size)
    }

    fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for (slot, target) in slots {
            e.mem.set_u32(vtable + slot, *target);
        }
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, vtable);
        object
    }

    fn store_first_word(e: &mut Engine, a: &[u32]) -> Ret {
        e.mem.set_u32(a[0], a[1]);
        answer(a[0])
    }

    fn str_chr(e: &mut Engine, a: &[u32]) -> Ret {
        let text = e.mem.cstr(a[0]);
        let at = text.iter().position(|c| u32::from(*c) == a[1]);
        answer(at.map_or(0, |i| a[0] + i as u32))
    }

    fn str_cmp(e: &mut Engine, a: &[u32]) -> Ret {
        answer(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
    }

    fn str_len(e: &mut Engine, a: &[u32]) -> Ret {
        answer(e.mem.cstr(a[0]).len() as u32)
    }

    fn str_str(e: &mut Engine, a: &[u32]) -> Ret {
        let haystack = e.mem.cstr(a[0]);
        let needle = e.mem.cstr(a[1]);
        let at = haystack
            .windows(needle.len())
            .position(|window| window == needle.as_slice());
        answer(at.map_or(0, |i| a[0] + i as u32))
    }

    fn stream(e: &mut Engine, data: &[u8], ok: bool, seekable: bool) -> u32 {
        let state = Rc::new(RefCell::new(StreamState {
            data: data.to_vec(),
            position: 0,
            ok,
            seekable,
        }));
        let slots: [u32; 7] = [0xc, 0x10, 0x1c, 0x20, 0x24, 0x28, 0x2c];
        let table: Vec<(u32, u32)> = slots.iter().map(|s| (*s, STREAM_SLOTS + s)).collect();
        let object = object_with_slots(e, &table);
        let s = Rc::clone(&state);
        e.register_double(STREAM_SLOTS + 0xc, move |e, a| {
            e.mem.set_u8(a[1], u8::from(s.borrow().ok));
            answer(a[1])
        });
        let s = Rc::clone(&state);
        e.register_double(STREAM_SLOTS + 0x10, move |e, a| {
            let mut st = s.borrow_mut();
            let count = (a[2] as usize).min(st.data.len() - st.position);
            let chunk = st.data[st.position..st.position + count].to_vec();
            e.mem.write(a[1], &chunk);
            st.position += count;
            answer(count as u32)
        });
        e.register(STREAM_SLOTS + 0x1c, zero);
        let s = Rc::clone(&state);
        e.register_double(STREAM_SLOTS + 0x20, move |_, _| {
            s.borrow_mut().position = 0;
            Ret::default()
        });
        let s = Rc::clone(&state);
        e.register_double(STREAM_SLOTS + 0x24, move |e, a| {
            e.mem.set_u8(a[1], u8::from(s.borrow().seekable));
            answer(a[1])
        });
        let s = Rc::clone(&state);
        e.register_double(STREAM_SLOTS + 0x28, move |_, a| {
            let mut st = s.borrow_mut();
            st.position = if a[2] == 2 {
                st.data.len()
            } else {
                a[1] as usize
            };
            Ret::default()
        });
        let s = Rc::clone(&state);
        e.register_double(STREAM_SLOTS + 0x2c, move |_, _| {
            answer(s.borrow().position as u32)
        });
        object
    }

    fn string_ptr_assign(e: &mut Engine, a: &[u32]) -> Ret {
        if a[1] == 0 {
            e.mem.set_u32(a[0], 0);
        } else {
            let text = e.mem.cstr(a[1]);
            let copy = e.mem.alloc(text.len() as u32 + 1);
            e.mem.set_cstr(copy, &text);
            e.mem.set_u32(a[0], copy | 1);
        }
        Ret::default()
    }

    fn string_ptr_set(e: &mut Engine, a: &[u32]) -> Ret {
        let text = e.mem.bytes(a[1], a[2]);
        let copy = e.mem.alloc(a[2] + 1);
        e.mem.set_cstr(copy, &text);
        e.mem.set_u32(a[0], copy | 1);
        Ret::default()
    }

    fn text(e: &mut Engine, s: &str) -> u32 {
        let at = e.mem.alloc(s.len() as u32 + 1);
        e.mem.set_cstr(at, s.as_bytes());
        at
    }

    fn to_int(e: &mut Engine, a: &[u32]) -> Ret {
        let text = String::from_utf8(e.mem.cstr(a[0])).unwrap();
        answer(text.trim().parse::<i32>().map_or(a[1], |n| n as u32))
    }

    fn zero(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }

    const ALLOCATOR_FREE: u32 = 0x0a60_0010;

    const DEPRECATED_SLOTS: u32 = 0x0a30_0000;

    type Frees = Rc<RefCell<Vec<[u32; 2]>>>;

    const REGISTRIES_SLOTS: u32 = 0x0a20_0000;

    const STREAM_SLOTS: u32 = 0x0a00_0000;

    struct StreamState {
        data: Vec<u8>,
        position: usize,
        ok: bool,
        seekable: bool,
    }

    const PACKFILE_MAGIC_FIRST: u32 = 0x57e0_e057;

    const PACKFILE_MAGIC_SECOND: u32 = 0x10c0_c010;

    fn packfile_bytes(version: &str) -> Vec<u8> {
        let mut bytes = vec![0u8; 0x80];
        bytes[0..4].copy_from_slice(&PACKFILE_MAGIC_FIRST.to_le_bytes());
        bytes[4..8].copy_from_slice(&PACKFILE_MAGIC_SECOND.to_le_bytes());
        bytes[0x10..0x14].copy_from_slice(&[1, 2, 3, 4]);
        bytes[0x28..0x28 + version.len()].copy_from_slice(version.as_bytes());
        bytes
    }

    #[test]
    fn load_new_packfile_on_heap() {
        Diff::new(entry!(0x00d4_8840, hkserializeutil_link::load_new_packfile_on_heap(u32, u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00d4_7970,0x00d4_8760,0x00db_b490,0x00db_b4f0,0x00db_a760,0x00db_a7f0,0x00db_b3f0,0x00d8_77d0, 0x00d8_7790, 0x00db_b360]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x010c_f000, 0x1000);
        e.map(0x011b_7000, 0x1000);
        e.map(0x0126_8000, 0x2000);
        for address in EXTERNAL {
            e.register(*address, zero);
        }
        e.register(STRING_STR, str_str);
        e.register(STRING_LEN, str_len);
        e.register(STRING_CHR, str_chr);
        e.register(STRING_COMPARE, str_cmp);
        e.register(MEMORY_COMPARE, mem_cmp);
        e.register(MEMORY_SET, mem_set);
        e.register(MEM_UTIL_SET, mem_set);
        e.register(CRT_MEMSET, mem_set);
        e.register(MEM_UTIL_COPY, mem_copy);
        e.register(STRING_TO_INT, to_int);
        e.register(STRING_PTR_CONSTRUCTOR, clear_word);
        e.register(STRING_PTR_ASSIGN, string_ptr_assign);
        e.register(STRING_PTR_SET, string_ptr_set);
        e.register(STRING_BUF_CONSTRUCTOR, store_first_word);
        for (address, text) in STRINGS {
            e.mem.set_cstr(*address, text.as_bytes());
        }
        e.mem.write(PLATFORM_LAYOUT_RULES, &[1, 2, 3, 4]);

        install_singletons(e);
        install_router(e);
        e.register(WORLD_WRAP_OBJECT, |_, a| answer(a[1] + 1));
        e.register(TO_OBJECT_WITH_REGISTRY, |_, a| answer(a[0] ^ 0xff00));


        e.register(RESOURCE_SLOTS + 0x1c, |_, _| answer(0x44));
        e.register(RESOURCE_SLOTS + 0x18, |_, _| answer(0x99));
        let resource = object_with_slots(
            e,
            &[(0x1c, RESOURCE_SLOTS + 0x1c), (0x18, RESOURCE_SLOTS + 0x18)],
        );
        e.register_double(CLASS_REGISTRY_LOOKUP, |_, a| {
            answer(if a[1] == 0x44 { 0xc1a5 } else { 0 })
        });
        let class_registry = object_with_slots(e, &[(0x10, CLASS_REGISTRY_LOOKUP)]);
        let current = text(e, "Havok-7.1.0-r1");
        e.register_double(CURRENT_VERSION, move |_, _| answer(current));
        e.register_double(NATIVE_PACKFILE_LOAD, move |_, _| answer(resource));
        let record = header(e, 2, Some("Havok-7.1.0-r1"), [1, 2, 3, 4]);
        let source = stream(e, &[1; 8], true, true);
        e.register(ARRAY_RESERVE, |e, a| {
            let data = e.mem.alloc(a[2]);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });

        let _frame = next_frame(e, 0x58);
args![class_registry, source, record, 0xe000u32, 0x7001u32+case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_serialize_util_load() {
        Diff::new(
            entry!(0x00d4_8d30, hkserializeutil_link::hk_serialize_util_load(u32, u32, u32) -> u32),
        )
        .goes_by_address(&[0x00cb_0c10])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x010c_f000, 0x1000);
            e.map(0x011b_7000, 0x1000);
            e.map(0x0126_8000, 0x2000);
            for address in EXTERNAL {
                e.register(*address, zero);
            }
            e.register(STRING_STR, str_str);
            e.register(STRING_LEN, str_len);
            e.register(STRING_CHR, str_chr);
            e.register(STRING_COMPARE, str_cmp);
            e.register(MEMORY_COMPARE, mem_cmp);
            e.register(MEMORY_SET, mem_set);
            e.register(MEM_UTIL_SET, mem_set);
            e.register(CRT_MEMSET, mem_set);
            e.register(MEM_UTIL_COPY, mem_copy);
            e.register(STRING_TO_INT, to_int);
            e.register(STRING_PTR_CONSTRUCTOR, clear_word);
            e.register(STRING_PTR_ASSIGN, string_ptr_assign);
            e.register(STRING_PTR_SET, string_ptr_set);
            e.register(STRING_BUF_CONSTRUCTOR, store_first_word);
            for (address, text) in STRINGS {
                e.mem.set_cstr(*address, text.as_bytes());
            }
            e.mem.write(PLATFORM_LAYOUT_RULES, &[1, 2, 3, 4]);

            install_singletons(e);
            let err = e.mem.alloc(8);
            args![0u32, err, case.word(0)].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_serialize_util_load_ov2() {
        Diff::new(entry!(0x00d4_8f00, hkserializeutil_link::hk_serialize_util_load_ov2(u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00dc_0fb0,0x00cb_0fa0,0x00dc_0cd0, 0x00cb_1280, 0x00cb_1290]).max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x010c_f000, 0x1000);
        e.map(0x011b_7000, 0x1000);
        e.map(0x0126_8000, 0x2000);
        for address in EXTERNAL {
            e.register(*address, zero);
        }
        e.register(STRING_STR, str_str);
        e.register(STRING_LEN, str_len);
        e.register(STRING_CHR, str_chr);
        e.register(STRING_COMPARE, str_cmp);
        e.register(MEMORY_COMPARE, mem_cmp);
        e.register(MEMORY_SET, mem_set);
        e.register(MEM_UTIL_SET, mem_set);
        e.register(CRT_MEMSET, mem_set);
        e.register(MEM_UTIL_COPY, mem_copy);
        e.register(STRING_TO_INT, to_int);
        e.register(STRING_PTR_CONSTRUCTOR, clear_word);
        e.register(STRING_PTR_ASSIGN, string_ptr_assign);
        e.register(STRING_PTR_SET, string_ptr_set);
        e.register(STRING_BUF_CONSTRUCTOR, store_first_word);
        for (address, text) in STRINGS {
            e.mem.set_cstr(*address, text.as_bytes());
        }
        e.mem.write(PLATFORM_LAYOUT_RULES, &[1, 2, 3, 4]);

        install_singletons(e);
        install_router(e);
        let current = text(e, "Havok-7.1.0-r1");
        e.register_double(CURRENT_VERSION, move |_, _| answer(current));
        e.register(NATIVE_PACKFILE_LOAD, |_, a| answer(a[0] + a[1] + a[2]));
        let bytes = packfile_bytes("Havok-7.1.0-r1");
        let buffer = e.mem.alloc(0x80);
        e.mem.write(buffer, &bytes);

args![buffer, 0x80u32-8*case.word(0), 0u32, 0u32].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_serialize_util_load_on_heap() {
        Diff::new(entry!(0x00d4_8fc0, hkserializeutil_link::hk_serialize_util_load_on_heap(u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00d4_93a0,0x00d4_9350,0x00d4_8840,0x00cb_0c00, 0x00cb_0a60, 0x00d4_8af0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x010c_f000, 0x1000);
        e.map(0x011b_7000, 0x1000);
        e.map(0x0126_8000, 0x2000);
        for address in EXTERNAL {
            e.register(*address, zero);
        }
        e.register(STRING_STR, str_str);
        e.register(STRING_LEN, str_len);
        e.register(STRING_CHR, str_chr);
        e.register(STRING_COMPARE, str_cmp);
        e.register(MEMORY_COMPARE, mem_cmp);
        e.register(MEMORY_SET, mem_set);
        e.register(MEM_UTIL_SET, mem_set);
        e.register(CRT_MEMSET, mem_set);
        e.register(MEM_UTIL_COPY, mem_copy);
        e.register(STRING_TO_INT, to_int);
        e.register(STRING_PTR_CONSTRUCTOR, clear_word);
        e.register(STRING_PTR_ASSIGN, string_ptr_assign);
        e.register(STRING_PTR_SET, string_ptr_set);
        e.register(STRING_BUF_CONSTRUCTOR, store_first_word);
        for (address, text) in STRINGS {
            e.mem.set_cstr(*address, text.as_bytes());
        }
        e.mem.write(PLATFORM_LAYOUT_RULES, &[1, 2, 3, 4]);

        install_singletons(e);
        install_router(e);
        let class_registry = object_with_slots(e, &[(0x10, CLASS_REGISTRY_LOOKUP)]);
        e.register(RESOURCE_SLOTS + 0x1c, |_, _| answer(0x44));
        let resource = object_with_slots(e, &[(0x1c, RESOURCE_SLOTS + 0x1c)]);
        e.register_double(CLASS_REGISTRY_LOOKUP, |_, _| answer(0));
        let current = text(e, "Havok-7.1.0-r1");
        e.register_double(CURRENT_VERSION, move |_, _| answer(current));
        e.register_double(NATIVE_PACKFILE_LOAD, move |_, _| answer(resource));
        e.register(ARRAY_RESERVE, |e, a| {
            let data = e.mem.alloc(a[2]);
            e.mem.set_u32(a[1], data);
            e.mem.set_u32(a[1] + 8, a[2]);
            Ret::default()
        });
        let source = stream(e, &packfile_bytes("Havok-7.1.0-r1"), true, true);

args![source, 0u32, class_registry, 0x7001u32+case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_serialize_util_is_loadable() {
        Diff::new(
            entry!(0x00d4_9240, hkserializeutil_link::hk_serialize_util_is_loadable(u32) -> u32),
        )
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x010c_f000, 0x1000);
            e.map(0x011b_7000, 0x1000);
            e.map(0x0126_8000, 0x2000);
            for address in EXTERNAL {
                e.register(*address, zero);
            }
            e.register(STRING_STR, str_str);
            e.register(STRING_LEN, str_len);
            e.register(STRING_CHR, str_chr);
            e.register(STRING_COMPARE, str_cmp);
            e.register(MEMORY_COMPARE, mem_cmp);
            e.register(MEMORY_SET, mem_set);
            e.register(MEM_UTIL_SET, mem_set);
            e.register(CRT_MEMSET, mem_set);
            e.register(MEM_UTIL_COPY, mem_copy);
            e.register(STRING_TO_INT, to_int);
            e.register(STRING_PTR_CONSTRUCTOR, clear_word);
            e.register(STRING_PTR_ASSIGN, string_ptr_assign);
            e.register(STRING_PTR_SET, string_ptr_set);
            e.register(STRING_BUF_CONSTRUCTOR, store_first_word);
            for (address, text) in STRINGS {
                e.mem.set_cstr(*address, text.as_bytes());
            }
            e.mem.write(PLATFORM_LAYOUT_RULES, &[1, 2, 3, 4]);

            install_singletons(e);
            install_router(e);
            let current = text(
                e,
                if case.word(0) == 0 {
                    "Havok-7.1.0-r1"
                } else {
                    "Havok-7.1.0-r2"
                },
            );
            e.register_double(CURRENT_VERSION, move |_, _| answer(current));
            args![0u32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkserverprocesshandler_link {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::serialization_and_statistics::hkserverprocesshandler_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const FREE: u32 = 0x0040_1030;

    const IARCHIVE_IS_OK: u32 = 0x00dd_90e0;

    const IARCHIVE_READ_ARRAY_GENERIC: u32 = 0x00dd_8fe0;

    const INPUT_OBJECT_CONSTRUCTOR: u32 = 0x00dd_abe0;

    const MAP_CLEANUP: u32 = 0x00a2_9680;

    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;

    const MAP_RESERVE: u32 = 0x00cb_1fe0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const OARCHIVE_IS_OK: u32 = 0x00d6_07e0;

    const OARCHIVE_WRITE_16: u32 = 0x00d6_0920;

    const OARCHIVE_WRITE_32: u32 = 0x00d6_0940;

    const OARCHIVE_WRITE_BYTE: u32 = 0x00d6_05d0;

    const OARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;

    const OUTPUT_OBJECT_CONSTRUCTOR: u32 = 0x00dd_a6e0;

    const REGISTRY_MAKE_PROCESS: u32 = 0x00dd_92f0;

    const ROUTER_CONSUME_COMMANDS: u32 = 0x00dd_9660;

    const ROUTER_OBJECT_CONSTRUCTOR: u32 = 0x00dd_9cc0;

    const ROUTER_REGISTER: u32 = 0x00dd_9600;

    const ROUTER_UNREGISTER: u32 = 0x00dd_95b0;

    const STRING_LEN: u32 = 0x00cb_10d0;

    const EXTERNAL: &[u32] = &[
        MEMORY_ROUTER,
        OARCHIVE_WRITE_32,
        OARCHIVE_WRITE_16,
        OARCHIVE_WRITE_RAW,
        OARCHIVE_WRITE_BYTE,
        OARCHIVE_IS_OK,
        IARCHIVE_READ_ARRAY_GENERIC,
        IARCHIVE_IS_OK,
        STRING_LEN,
        FREE,
        MAP_CLEAR_AND_DEALLOCATE,
        MAP_CLEANUP,
        MAP_RESERVE,
        ROUTER_REGISTER,
        ROUTER_UNREGISTER,
        ROUTER_CONSUME_COMMANDS,
        REGISTRY_MAKE_PROCESS,
        ARRAY_RESERVE_MORE,
        INPUT_OBJECT_CONSTRUCTOR,
        OUTPUT_OBJECT_CONSTRUCTOR,
        ROUTER_OBJECT_CONSTRUCTOR,
    ];

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn handler_with_processes(e: &mut Engine, ids: &[u32], log: &Log) -> u32 {
        let this = e.mem.alloc(0x60);
        let data = e.mem.alloc(4 * ids.len().max(1) as u32);
        for (i, id) in ids.iter().enumerate() {
            let p = process(e, *id, log);
            e.mem.set_u32(data + 4 * i as u32, p);
        }
        e.mem.set_u32(this + 0x38, data);
        e.mem.set_u32(this + 0x3c, ids.len() as u32);
        e.mem.set_u32(this + 0x40, 8);
        this
    }

    fn install_allocator(e: &mut Engine) -> (u32, Log) {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let l = Rc::clone(&log);
        e.register_double(0x0b00_0004, move |e, a| {
            l.borrow_mut().push((4, a[1..].to_vec()));
            answer(e.mem.alloc(a[1]))
        });
        let l = Rc::clone(&log);
        e.register_double(0x0b00_0008, move |_, a| {
            l.borrow_mut().push((8, a[1..].to_vec()));
            Ret::default()
        });
        let l = Rc::clone(&log);
        e.register_double(0x0b00_000c, move |e, a| {
            l.borrow_mut().push((0xc, vec![e.mem.u32(a[1])]));
            let size = e.mem.u32(a[1]);
            e.mem.set_u32(a[1], size * 2);
            answer(e.mem.alloc(size * 2))
        });
        let l = Rc::clone(&log);
        e.register_double(0x0b00_0010, move |_, a| {
            l.borrow_mut().push((0x10, a[1..].to_vec()));
            Ret::default()
        });
        let allocator = object_with_slots(
            e,
            &[
                (4, 0x0b00_0004),
                (8, 0x0b00_0008),
                (0xc, 0x0b00_000c),
                (0x10, 0x0b00_0010),
            ],
        );
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| answer(router));
        (allocator, log)
    }

    fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for (slot, target) in slots {
            e.mem.set_u32(vtable + slot, *target);
        }
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, vtable);
        object
    }

    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    fn process(e: &mut Engine, id: u32, log: &Log) -> u32 {
        let base = 0x0b20_0000 + 0x100 * id;
        e.register_double(base + 4, move |_, _| answer(id));
        let l = Rc::clone(log);
        e.register_double(base + 0x18, move |_, a| {
            l.borrow_mut().push((id, a[1..].to_vec()));
            Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(base, move |_, a| {
            l.borrow_mut().push((0x1000 + id, a[1..].to_vec()));
            Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(base + 0x14, move |_, _| {
            l.borrow_mut().push((0x2000 + id, vec![]));
            Ret::default()
        });
        object_with_slots(
            e,
            &[
                (0, base),
                (4, base + 4),
                (0x14, base + 0x14),
                (0x18, base + 0x18),
            ],
        )
    }

    #[test]
    fn hk_server_process_handler_destructor() {
        Diff::new(entry!(
            0x00d6_10e0,
            hkserverprocesshandler_link::hk_server_process_handler_destructor(u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00a2_9680, 0x00cb_1a90])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0126_9000, 0x1000);
            for address in EXTERNAL {
                e.register(*address, |_, _| Ret::default());
            }

            let (_allocator, _log) = install_allocator(e);
            let events: Log = Rc::new(RefCell::new(Vec::new()));
            let this = handler_with_processes(e, &[1, 2], &events);

            let object = |e: &mut Engine, tag: u32| {
                let l = Rc::clone(&events);
                e.register_double(0x0b40_0000 + tag, move |_, a| {
                    l.borrow_mut().push((tag, a[1..].to_vec()));
                    Ret::default()
                });
                object_with_slots(e, &[(0, 0x0b40_0000 + tag)])
            };
            let a = object(e, 0x14);
            let b = object(e, 0x18);
            e.mem.set_u32(this + 0x14, a);
            e.mem.set_u32(this + 0x18, b);

            let _storage = e.mem.u32(this + 0x38);
            e.mem.set_u32(this + 0x4c, 0x8000_0010);
            e.mem.set_u32(this + 0x48, 5 - case.word(0));

            args![this].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkstatisticscollectorutil_link {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::serialization_and_statistics::hkstatisticscollectorutil_link;
    use std::cell::RefCell;
    use std::rc::Rc;
    const CLASS_GET_DECLARED_MEMBER: u32 = 0x00d4_6f80;

    const CLASS_GET_NUM_DECLARED_MEMBERS: u32 = 0x00d4_6f70;

    const CLASS_GET_OBJECT_SIZE: u32 = 0x00d4_70d0;

    const CLASS_GET_PARENT: u32 = 0x00d4_6d50;

    const CLASS_HAS_VTABLE: u32 = 0x00d4_70f0;

    const COLLECTOR_ADD_STRING_PTR: u32 = 0x00d0_7030;

    const MEMBER_GET_CSTYLE_ARRAY_SIZE: u32 = 0x00d8_6940;

    const MEMBER_GET_STRUCT_CLASS: u32 = 0x00d8_6910;

    const MEMBER_GET_TYPE_PROPERTIES: u32 = 0x00d8_68a0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const NAME_MEMBER: u32 = 0x0109_4398;

    const STRING_COMPARE: u32 = 0x00cb_0fa0;

    const STRING_LEN: u32 = 0x00cb_10d0;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    fn class(e: &mut Engine, members: &[u32], parent: u32, size: u32, vtable: bool) -> u32 {
        let record = e.mem.alloc(0x20);
        let list = e.mem.alloc(4 * members.len().max(1) as u32);
        for (i, m) in members.iter().enumerate() {
            e.mem.set_u32(list + 4 * i as u32, *m);
        }
        e.mem.set_u32(record, members.len() as u32);
        e.mem.set_u32(record + 4, parent);
        e.mem.set_u32(record + 8, list);
        e.mem.set_u32(record + 0xc, size);
        e.mem.set_u8(record + 0x10, u8::from(vtable));
        record
    }

    fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for (slot, target) in slots {
            e.mem.set_u32(vtable + slot, *target);
        }
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, vtable);
        object
    }

    struct Member {
        kind: u8,
        item: u8,
        flags: u16,
        offset: u16,
        struct_class: u32,
        array_size: u32,
    }

    const PLAIN: Member = Member {
        kind: 1,
        item: 0,
        flags: 0,
        offset: 0,
        struct_class: 0,
        array_size: 1,
    };

    fn member(e: &mut Engine, name: &str, m: Member) -> u32 {
        let record = e.mem.alloc(0x20);
        let name = text(e, name);
        e.mem.set_u32(record, name);
        e.mem.set_u8(record + 0xc, m.kind);
        e.mem.set_u8(record + 0xd, m.item);
        e.mem.set_u16(record + 0x10, m.flags);
        e.mem.set_u16(record + 0x12, m.offset);
        e.mem.set_u32(record + 0x14, m.struct_class);
        e.mem.set_u32(record + 0x18, m.array_size);
        record
    }

    fn text(e: &mut Engine, s: &str) -> u32 {
        let at = e.mem.alloc(s.len() as u32 + 1);
        e.mem.set_cstr(at, s.as_bytes());
        at
    }

    #[test]
    fn hk_statistics_collector_util_add_object() {
        Diff::new(entry!(
            0x00cf_6030,
            hkstatisticscollectorutil_link::hk_statistics_collector_util_add_object(
                u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00d4_70f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0109_4000, 0x1000);
            e.mem.set_cstr(NAME_MEMBER, b"name");
            e.register(CLASS_GET_NUM_DECLARED_MEMBERS, |e, a| {
                answer(e.mem.u32(a[0]))
            });
            e.register(CLASS_GET_DECLARED_MEMBER, |e, a| {
                let members = e.mem.u32(a[0] + 8);
                answer(e.mem.u32(members + 4 * a[1]))
            });
            e.register(CLASS_GET_PARENT, |e, a| answer(e.mem.u32(a[0] + 4)));
            e.register(CLASS_GET_OBJECT_SIZE, |e, a| answer(e.mem.u32(a[0] + 0xc)));
            e.register(CLASS_HAS_VTABLE, |e, a| {
                let flag = e.mem.u8(a[0] + 0x10);
                e.mem.set_u8(a[1], flag);
                answer(a[1])
            });
            e.register(MEMBER_GET_STRUCT_CLASS, |e, a| {
                answer(e.mem.u32(a[0] + 0x14))
            });
            e.register(MEMBER_GET_CSTYLE_ARRAY_SIZE, |e, a| {
                answer(e.mem.u32(a[0] + 0x18))
            });

            let properties = e.mem.alloc(0x400);
            for kind in 0..0x40u32 {
                let record = properties + 0x10 * kind;
                e.mem.set_u8(record, kind as u8);
                e.mem.set_u16(record + 8, if kind == 0x19 { 0 } else { 4 });
            }
            e.register_double(MEMBER_GET_TYPE_PROPERTIES, move |_, a| {
                answer(properties + 0x10 * a[0])
            });
            e.register(STRING_LEN, |e, a| answer(e.mem.cstr(a[0]).len() as u32));
            e.register(STRING_COMPARE, |e, a| {
                answer(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
            });
            let log: Log = Rc::new(RefCell::new(Vec::new()));

            let mut slots = Vec::new();
            for slot in [0xcu32, 0x10, 0x14, 0x18, 0x1c] {
                let l = Rc::clone(&log);
                e.register_double(0x0e00_0000 + slot, move |_, a| {
                    l.borrow_mut().push((slot, a[1..].to_vec()));
                    Ret::default()
                });
                slots.push((slot, 0x0e00_0000 + slot));
            }
            let collector = object_with_slots(e, &slots);
            let l = Rc::clone(&log);
            e.register_double(COLLECTOR_ADD_STRING_PTR, move |_, a| {
                l.borrow_mut().push((0xffff, a[1..].to_vec()));
                Ret::default()
            });

            let l = Rc::clone(&log);
            e.register_double(0x0e10_002c, move |_, a| {
                l.borrow_mut().push((0x2c, a[1..].to_vec()));
                answer(a[2] + 0x10)
            });
            let allocator = object_with_slots(e, &[(0x2c, 0x0e10_002c)]);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| answer(router));
            let (_, collector) = (log, collector);

            let next_frame = |e: &mut Engine, size: u32| e.next_stack_local(size);
            let seen: Rc<RefCell<Vec<u32>>> = Rc::default();
            let s = Rc::clone(&seen);
            e.register_double(CLASS_HAS_VTABLE, move |e, a| {
                s.borrow_mut().push(a[1]);
                e.mem.set_u8(a[1], 0);
                answer(a[1])
            });
            let plain = class(e, &[], 0, 8, false);

            let _frame = next_frame(e, 0x1c);
            args![0xaau32, 0x1000u32 + case.word(0), plain, collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_statistics_collector_util_add_object_contents() {
        Diff::new(entry!(
            0x00cf_60d0,
            hkstatisticscollectorutil_link::hk_statistics_collector_util_add_object_contents(
                u32, u32, u32, u32
            )
        ))
        .goes_by_address(&[0x00d4_70f0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0109_4000, 0x1000);
            e.mem.set_cstr(NAME_MEMBER, b"name");
            e.register(CLASS_GET_NUM_DECLARED_MEMBERS, |e, a| {
                answer(e.mem.u32(a[0]))
            });
            e.register(CLASS_GET_DECLARED_MEMBER, |e, a| {
                let members = e.mem.u32(a[0] + 8);
                answer(e.mem.u32(members + 4 * a[1]))
            });
            e.register(CLASS_GET_PARENT, |e, a| answer(e.mem.u32(a[0] + 4)));
            e.register(CLASS_GET_OBJECT_SIZE, |e, a| answer(e.mem.u32(a[0] + 0xc)));
            e.register(CLASS_HAS_VTABLE, |e, a| {
                let flag = e.mem.u8(a[0] + 0x10);
                e.mem.set_u8(a[1], flag);
                answer(a[1])
            });
            e.register(MEMBER_GET_STRUCT_CLASS, |e, a| {
                answer(e.mem.u32(a[0] + 0x14))
            });
            e.register(MEMBER_GET_CSTYLE_ARRAY_SIZE, |e, a| {
                answer(e.mem.u32(a[0] + 0x18))
            });

            let properties = e.mem.alloc(0x400);
            for kind in 0..0x40u32 {
                let record = properties + 0x10 * kind;
                e.mem.set_u8(record, kind as u8);
                e.mem.set_u16(record + 8, if kind == 0x19 { 0 } else { 4 });
            }
            e.register_double(MEMBER_GET_TYPE_PROPERTIES, move |_, a| {
                answer(properties + 0x10 * a[0])
            });
            e.register(STRING_LEN, |e, a| answer(e.mem.cstr(a[0]).len() as u32));
            e.register(STRING_COMPARE, |e, a| {
                answer(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
            });
            let log: Log = Rc::new(RefCell::new(Vec::new()));

            let mut slots = Vec::new();
            for slot in [0xcu32, 0x10, 0x14, 0x18, 0x1c] {
                let l = Rc::clone(&log);
                e.register_double(0x0e00_0000 + slot, move |_, a| {
                    l.borrow_mut().push((slot, a[1..].to_vec()));
                    Ret::default()
                });
                slots.push((slot, 0x0e00_0000 + slot));
            }
            let collector = object_with_slots(e, &slots);
            let l = Rc::clone(&log);
            e.register_double(COLLECTOR_ADD_STRING_PTR, move |_, a| {
                l.borrow_mut().push((0xffff, a[1..].to_vec()));
                Ret::default()
            });

            let l = Rc::clone(&log);
            e.register_double(0x0e10_002c, move |_, a| {
                l.borrow_mut().push((0x2c, a[1..].to_vec()));
                answer(a[2] + 0x10)
            });
            let allocator = object_with_slots(e, &[(0x2c, 0x0e10_002c)]);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| answer(router));
            let (_, collector) = (log, collector);

            let next_frame = |e: &mut Engine, size: u32| e.next_stack_local(size);
            let seen: Rc<RefCell<Vec<u32>>> = Rc::default();
            let s = Rc::clone(&seen);
            e.register_double(CLASS_HAS_VTABLE, move |e, a| {
                s.borrow_mut().push(a[1]);
                e.mem.set_u8(a[1], 0);
                answer(a[1])
            });
            let plain = class(e, &[], 0, 8, false);

            let frame = next_frame(e, 0x1c);
            e.call(
                0x00cf_6030,
                &args![0xaau32, 0x1000u32 + case.word(0), plain, collector],
            );
            assert_eq!(seen.borrow()[0], frame + 0x10);
            let _frame = next_frame(e, 0x1c);
            args![0xaau32, 0x1000u32, plain, collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn find_object_name() {
        Diff::new(
            entry!(0x00cf_6210, hkstatisticscollectorutil_link::find_object_name(u32, u32) -> u32),
        )
        .goes_by_address(&[
            0x00d4_6f70,
            0x00d4_6f80,
            0x00cb_0fa0,
            0x00d8_7180,
            0x00d8_7220,
        ])
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0109_4000, 0x1000);
            e.mem.set_cstr(NAME_MEMBER, b"name");
            e.register(CLASS_GET_NUM_DECLARED_MEMBERS, |e, a| {
                answer(e.mem.u32(a[0]))
            });
            e.register(CLASS_GET_DECLARED_MEMBER, |e, a| {
                let members = e.mem.u32(a[0] + 8);
                answer(e.mem.u32(members + 4 * a[1]))
            });
            e.register(CLASS_GET_PARENT, |e, a| answer(e.mem.u32(a[0] + 4)));
            e.register(CLASS_GET_OBJECT_SIZE, |e, a| answer(e.mem.u32(a[0] + 0xc)));
            e.register(CLASS_HAS_VTABLE, |e, a| {
                let flag = e.mem.u8(a[0] + 0x10);
                e.mem.set_u8(a[1], flag);
                answer(a[1])
            });
            e.register(MEMBER_GET_STRUCT_CLASS, |e, a| {
                answer(e.mem.u32(a[0] + 0x14))
            });
            e.register(MEMBER_GET_CSTYLE_ARRAY_SIZE, |e, a| {
                answer(e.mem.u32(a[0] + 0x18))
            });

            let properties = e.mem.alloc(0x400);
            for kind in 0..0x40u32 {
                let record = properties + 0x10 * kind;
                e.mem.set_u8(record, kind as u8);
                e.mem.set_u16(record + 8, if kind == 0x19 { 0 } else { 4 });
            }
            e.register_double(MEMBER_GET_TYPE_PROPERTIES, move |_, a| {
                answer(properties + 0x10 * a[0])
            });
            e.register(STRING_LEN, |e, a| answer(e.mem.cstr(a[0]).len() as u32));
            e.register(STRING_COMPARE, |e, a| {
                answer(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
            });
            let log: Log = Rc::new(RefCell::new(Vec::new()));

            let mut slots = Vec::new();
            for slot in [0xcu32, 0x10, 0x14, 0x18, 0x1c] {
                let l = Rc::clone(&log);
                e.register_double(0x0e00_0000 + slot, move |_, a| {
                    l.borrow_mut().push((slot, a[1..].to_vec()));
                    Ret::default()
                });
                slots.push((slot, 0x0e00_0000 + slot));
            }
            let collector = object_with_slots(e, &slots);
            let l = Rc::clone(&log);
            e.register_double(COLLECTOR_ADD_STRING_PTR, move |_, a| {
                l.borrow_mut().push((0xffff, a[1..].to_vec()));
                Ret::default()
            });

            let l = Rc::clone(&log);
            e.register_double(0x0e10_002c, move |_, a| {
                l.borrow_mut().push((0x2c, a[1..].to_vec()));
                answer(a[2] + 0x10)
            });
            let allocator = object_with_slots(e, &[(0x2c, 0x0e10_002c)]);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| answer(router));
            let (_, collector) = (log, collector);

            let next_frame = |e: &mut Engine, size: u32| e.next_stack_local(size);
            let seen: Rc<RefCell<Vec<u32>>> = Rc::default();
            let s = Rc::clone(&seen);
            e.register_double(CLASS_HAS_VTABLE, move |e, a| {
                s.borrow_mut().push(a[1]);
                e.mem.set_u8(a[1], 0);
                answer(a[1])
            });
            let plain = class(e, &[], 0, 8, false);

            let frame = next_frame(e, 0x1c);
            e.call(0x00cf_6030, &args![0xaau32, 0x1000u32, plain, collector]);
            assert_eq!(seen.borrow()[0], frame + 0x10);
            let frame = next_frame(e, 0x1c);
            e.call(0x00cf_60d0, &args![0xaau32, 0x1000u32, plain, collector]);
            assert_eq!(seen.borrow()[1], frame + 0x10);

            let complex_member = member(
                e,
                "c",
                Member {
                    kind: 0x1d,
                    ..PLAIN
                },
            );
            let complex = class(e, &[complex_member], 0, 0x10, false);
            let frame = next_frame(e, 0x28);
            e.call(
                0x00cf_63c0,
                &args![0xaau32, complex, 0x1000u32, 1i32, collector],
            );
            assert_eq!(seen.borrow()[2], frame + 0x20);

            let out = e.mem.alloc(4);
            let frame = next_frame(e, 0x10);
            e.call(0x00cf_6380, &args![out, plain]);
            assert_eq!(e.mem.u8(frame + 0xc), 1);

            let object = e.mem.alloc(0x40);
            let name = member(
                e,
                "name",
                Member {
                    kind: 0x1d,
                    offset: 0x10 + 4 * case.word(0) as u16,
                    ..PLAIN
                },
            );
            let owner = class(e, &[name], 0, 0x40, false);
            let _frame = next_frame(e, 0x14);
            args![owner, object].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_statistics_collector_util_is_class_simple() {
        Diff::new(entry!(0x00cf_6380, hkstatisticscollectorutil_link::hk_statistics_collector_util_is_class_simple(u32, u32) -> u32)).goes_by_address(&[0x00cf_6330,0x00d4_6d50]).max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0109_4000, 0x1000);
        e.mem.set_cstr(NAME_MEMBER, b"name");
        e.register(CLASS_GET_NUM_DECLARED_MEMBERS, |e, a| {
            answer(e.mem.u32(a[0]))
        });
        e.register(CLASS_GET_DECLARED_MEMBER, |e, a| {
            let members = e.mem.u32(a[0] + 8);
            answer(e.mem.u32(members + 4 * a[1]))
        });
        e.register(CLASS_GET_PARENT, |e, a| answer(e.mem.u32(a[0] + 4)));
        e.register(CLASS_GET_OBJECT_SIZE, |e, a| answer(e.mem.u32(a[0] + 0xc)));
        e.register(CLASS_HAS_VTABLE, |e, a| {
            let flag = e.mem.u8(a[0] + 0x10);
            e.mem.set_u8(a[1], flag);
            answer(a[1])
        });
        e.register(MEMBER_GET_STRUCT_CLASS, |e, a| {
            answer(e.mem.u32(a[0] + 0x14))
        });
        e.register(MEMBER_GET_CSTYLE_ARRAY_SIZE, |e, a| {
            answer(e.mem.u32(a[0] + 0x18))
        });

        let properties = e.mem.alloc(0x400);
        for kind in 0..0x40u32 {
            let record = properties + 0x10 * kind;
            e.mem.set_u8(record, kind as u8);
            e.mem.set_u16(record + 8, if kind == 0x19 { 0 } else { 4 });
        }
        e.register_double(MEMBER_GET_TYPE_PROPERTIES, move |_, a| {
            answer(properties + 0x10 * a[0])
        });
        e.register(STRING_LEN, |e, a| answer(e.mem.cstr(a[0]).len() as u32));
        e.register(STRING_COMPARE, |e, a| {
            answer(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
        });
        let log: Log = Rc::new(RefCell::new(Vec::new()));

        let mut slots = Vec::new();
        for slot in [0xcu32, 0x10, 0x14, 0x18, 0x1c] {
            let l = Rc::clone(&log);
            e.register_double(0x0e00_0000 + slot, move |_, a| {
                l.borrow_mut().push((slot, a[1..].to_vec()));
                Ret::default()
            });
            slots.push((slot, 0x0e00_0000 + slot));
        }
        let collector = object_with_slots(e, &slots);
        let l = Rc::clone(&log);
        e.register_double(COLLECTOR_ADD_STRING_PTR, move |_, a| {
            l.borrow_mut().push((0xffff, a[1..].to_vec()));
            Ret::default()
        });

        let l = Rc::clone(&log);
        e.register_double(0x0e10_002c, move |_, a| {
            l.borrow_mut().push((0x2c, a[1..].to_vec()));
            answer(a[2] + 0x10)
        });
        let allocator = object_with_slots(e, &[(0x2c, 0x0e10_002c)]);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| answer(router));
        let ( _, collector) = (log, collector);


        let next_frame = |e: &mut Engine, size: u32| e.next_stack_local(size);
        let seen: Rc<RefCell<Vec<u32>>> = Rc::default();
        let s = Rc::clone(&seen);
        e.register_double(CLASS_HAS_VTABLE, move |e, a| {
            s.borrow_mut().push(a[1]);
            e.mem.set_u8(a[1], 0);
            answer(a[1])
        });
        let plain = class(e, &[], 0, 8+case.word(0)*4, false);

        let frame = next_frame(e, 0x1c);
        e.call(0x00cf_6030, &args![0xaau32, 0x1000u32, plain, collector]);
        assert_eq!(seen.borrow()[0], frame + 0x10);
        let frame = next_frame(e, 0x1c);
        e.call(0x00cf_60d0, &args![0xaau32, 0x1000u32, plain, collector]);
        assert_eq!(seen.borrow()[1], frame + 0x10);

        let complex_member = member(
            e,
            "c",
            Member {
                kind: 0x1d,
                ..PLAIN
            },
        );
        let complex = class(e, &[complex_member], 0, 0x10, false);
        let frame = next_frame(e, 0x28);
        e.call(
            0x00cf_63c0,
            &args![0xaau32, complex, 0x1000u32, 1i32, collector],
        );
        assert_eq!(seen.borrow()[2], frame + 0x20);

        let out = e.mem.alloc(4);
        let _frame = next_frame(e, 0x10);
args![out, plain].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_statistics_collector_util_add_homogeneous_array_contents() {
        Diff::new(entry!(0x00cf_63c0, hkstatisticscollectorutil_link::hk_statistics_collector_util_add_homogeneous_array_contents(u32, u32, u32, i32, u32))).goes_by_address(&[0x00cf_6380,0x00d4_70d0,0x00d4_70f0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0109_4000, 0x1000);
        e.mem.set_cstr(NAME_MEMBER, b"name");
        e.register(CLASS_GET_NUM_DECLARED_MEMBERS, |e, a| {
            answer(e.mem.u32(a[0]))
        });
        e.register(CLASS_GET_DECLARED_MEMBER, |e, a| {
            let members = e.mem.u32(a[0] + 8);
            answer(e.mem.u32(members + 4 * a[1]))
        });
        e.register(CLASS_GET_PARENT, |e, a| answer(e.mem.u32(a[0] + 4)));
        e.register(CLASS_GET_OBJECT_SIZE, |e, a| answer(e.mem.u32(a[0] + 0xc)));
        e.register(CLASS_HAS_VTABLE, |e, a| {
            let flag = e.mem.u8(a[0] + 0x10);
            e.mem.set_u8(a[1], flag);
            answer(a[1])
        });
        e.register(MEMBER_GET_STRUCT_CLASS, |e, a| {
            answer(e.mem.u32(a[0] + 0x14))
        });
        e.register(MEMBER_GET_CSTYLE_ARRAY_SIZE, |e, a| {
            answer(e.mem.u32(a[0] + 0x18))
        });

        let properties = e.mem.alloc(0x400);
        for kind in 0..0x40u32 {
            let record = properties + 0x10 * kind;
            e.mem.set_u8(record, kind as u8);
            e.mem.set_u16(record + 8, if kind == 0x19 { 0 } else { 4 });
        }
        e.register_double(MEMBER_GET_TYPE_PROPERTIES, move |_, a| {
            answer(properties + 0x10 * a[0])
        });
        e.register(STRING_LEN, |e, a| answer(e.mem.cstr(a[0]).len() as u32));
        e.register(STRING_COMPARE, |e, a| {
            answer(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
        });
        let log: Log = Rc::new(RefCell::new(Vec::new()));

        let mut slots = Vec::new();
        for slot in [0xcu32, 0x10, 0x14, 0x18, 0x1c] {
            let l = Rc::clone(&log);
            e.register_double(0x0e00_0000 + slot, move |_, a| {
                l.borrow_mut().push((slot, a[1..].to_vec()));
                Ret::default()
            });
            slots.push((slot, 0x0e00_0000 + slot));
        }
        let collector = object_with_slots(e, &slots);
        let l = Rc::clone(&log);
        e.register_double(COLLECTOR_ADD_STRING_PTR, move |_, a| {
            l.borrow_mut().push((0xffff, a[1..].to_vec()));
            Ret::default()
        });

        let l = Rc::clone(&log);
        e.register_double(0x0e10_002c, move |_, a| {
            l.borrow_mut().push((0x2c, a[1..].to_vec()));
            answer(a[2] + 0x10)
        });
        let allocator = object_with_slots(e, &[(0x2c, 0x0e10_002c)]);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| answer(router));
        let ( _, collector) = (log, collector);


        let next_frame = |e: &mut Engine, size: u32| e.next_stack_local(size);
        let seen: Rc<RefCell<Vec<u32>>> = Rc::default();
        let s = Rc::clone(&seen);
        e.register_double(CLASS_HAS_VTABLE, move |e, a| {
            s.borrow_mut().push(a[1]);
            e.mem.set_u8(a[1], 0);
            answer(a[1])
        });
        let plain = class(e, &[], 0, 8, false);

        let frame = next_frame(e, 0x1c);
        e.call(0x00cf_6030, &args![0xaau32, 0x1000u32+case.word(0), plain, collector]);
        assert_eq!(seen.borrow()[0], frame + 0x10);
        let frame = next_frame(e, 0x1c);
        e.call(0x00cf_60d0, &args![0xaau32, 0x1000u32, plain, collector]);
        assert_eq!(seen.borrow()[1], frame + 0x10);

        let complex_member = member(
            e,
            "c",
            Member {
                kind: 0x1d,
                ..PLAIN
            },
        );
        let complex = class(e, &[complex_member], 0, 0x10, false);
        let _frame = next_frame(e, 0x28);
args![0xaau32, complex, 0x1000u32, 1i32, collector].to_vec()
}).run().assert_same();
    }

    #[test]
    fn hk_statistics_collector_util_add_array_contents() {
        Diff::new(entry!(
            0x00cf_6460,
            hkstatisticscollectorutil_link::hk_statistics_collector_util_add_array_contents(
                u32, u32, i32, u32
            )
        ))
        .goes_by_address(&[
            0x00d8_6910,
            0x00cf_6210,
            0x00cf_6030,
            0x00cf_63c0,
            0x00cf_5fe0,
            0x00d0_7030,
        ])
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, case| {
            e.map(0x0109_4000, 0x1000);
            e.mem.set_cstr(NAME_MEMBER, b"name");
            e.register(CLASS_GET_NUM_DECLARED_MEMBERS, |e, a| {
                answer(e.mem.u32(a[0]))
            });
            e.register(CLASS_GET_DECLARED_MEMBER, |e, a| {
                let members = e.mem.u32(a[0] + 8);
                answer(e.mem.u32(members + 4 * a[1]))
            });
            e.register(CLASS_GET_PARENT, |e, a| answer(e.mem.u32(a[0] + 4)));
            e.register(CLASS_GET_OBJECT_SIZE, |e, a| answer(e.mem.u32(a[0] + 0xc)));
            e.register(CLASS_HAS_VTABLE, |e, a| {
                let flag = e.mem.u8(a[0] + 0x10);
                e.mem.set_u8(a[1], flag);
                answer(a[1])
            });
            e.register(MEMBER_GET_STRUCT_CLASS, |e, a| {
                answer(e.mem.u32(a[0] + 0x14))
            });
            e.register(MEMBER_GET_CSTYLE_ARRAY_SIZE, |e, a| {
                answer(e.mem.u32(a[0] + 0x18))
            });

            let properties = e.mem.alloc(0x400);
            for kind in 0..0x40u32 {
                let record = properties + 0x10 * kind;
                e.mem.set_u8(record, kind as u8);
                e.mem.set_u16(record + 8, if kind == 0x19 { 0 } else { 4 });
            }
            e.register_double(MEMBER_GET_TYPE_PROPERTIES, move |_, a| {
                answer(properties + 0x10 * a[0])
            });
            e.register(STRING_LEN, |e, a| answer(e.mem.cstr(a[0]).len() as u32));
            e.register(STRING_COMPARE, |e, a| {
                answer(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
            });
            let log: Log = Rc::new(RefCell::new(Vec::new()));

            let mut slots = Vec::new();
            for slot in [0xcu32, 0x10, 0x14, 0x18, 0x1c] {
                let l = Rc::clone(&log);
                e.register_double(0x0e00_0000 + slot, move |_, a| {
                    l.borrow_mut().push((slot, a[1..].to_vec()));
                    Ret::default()
                });
                slots.push((slot, 0x0e00_0000 + slot));
            }
            let collector = object_with_slots(e, &slots);
            let l = Rc::clone(&log);
            e.register_double(COLLECTOR_ADD_STRING_PTR, move |_, a| {
                l.borrow_mut().push((0xffff, a[1..].to_vec()));
                Ret::default()
            });

            let l = Rc::clone(&log);
            e.register_double(0x0e10_002c, move |_, a| {
                l.borrow_mut().push((0x2c, a[1..].to_vec()));
                answer(a[2] + 0x10)
            });
            let allocator = object_with_slots(e, &[(0x2c, 0x0e10_002c)]);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| answer(router));
            let l = Rc::clone(&log);
            e.register_double(0x00cf_63c0, move |_, a| {
                l.borrow_mut().push((0x63c0, a.to_vec()));
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(0x00cf_5fe0, move |_, a| {
                l.borrow_mut().push((0x5fe0, a.to_vec()));
                Ret::default()
            });
            let (_log, collector) = (log, collector);

            let name_member = member(
                e,
                "name",
                Member {
                    kind: 0x1d,
                    offset: 0,
                    ..PLAIN
                },
            );
            let node = class(e, &[name_member], 0, 8, false);
            let first = e.mem.alloc(8);
            let first_name = text(e, "first");
            e.mem.set_u32(first, first_name);
            let second = e.mem.alloc(8);
            let pointers = e.mem.alloc(8);
            e.mem.set_u32(pointers, first);
            e.mem.set_u32(pointers + 4, second);
            let (item, struct_class, count) = match case.word(0) {
                0 => (0x14u8, node, 2i32),
                1 => (0x14u8, node, 1i32),
                2 => (0x19u8, node, 2i32),
                3 => (0x1du8, 0u32, 2i32),
                4 => (0x21u8, 0u32, 2i32),
                5 => (0x01u8, 0u32, 2i32),
                _ => (0x14u8, node, 0i32),
            };
            let list = member(
                e,
                "nodes",
                Member {
                    kind: 0x16,
                    item,
                    struct_class,
                    ..PLAIN
                },
            );
            args![list, pointers, count, collector].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_statistics_collector_util_add_class_contents() {
        Diff::new(entry!(
            0x00cf_6580,
            hkstatisticscollectorutil_link::hk_statistics_collector_util_add_class_contents(
                u32, u32, u32
            )
        ))
        .goes_by_address(&[
            0x00d4_6f70,
            0x00d4_6f80,
            0x00d8_7180,
            0x00d8_6940,
            0x00d8_7220,
            0x00cf_5fe0,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0109_4000, 0x1000);
            e.mem.set_cstr(NAME_MEMBER, b"name");
            e.register(CLASS_GET_NUM_DECLARED_MEMBERS, |e, a| {
                answer(e.mem.u32(a[0]))
            });
            e.register(CLASS_GET_DECLARED_MEMBER, |e, a| {
                let members = e.mem.u32(a[0] + 8);
                answer(e.mem.u32(members + 4 * a[1]))
            });
            e.register(CLASS_GET_PARENT, |e, a| answer(e.mem.u32(a[0] + 4)));
            e.register(CLASS_GET_OBJECT_SIZE, |e, a| answer(e.mem.u32(a[0] + 0xc)));
            e.register(CLASS_HAS_VTABLE, |e, a| {
                let flag = e.mem.u8(a[0] + 0x10);
                e.mem.set_u8(a[1], flag);
                answer(a[1])
            });
            e.register(MEMBER_GET_STRUCT_CLASS, |e, a| {
                answer(e.mem.u32(a[0] + 0x14))
            });
            e.register(MEMBER_GET_CSTYLE_ARRAY_SIZE, |e, a| {
                answer(e.mem.u32(a[0] + 0x18))
            });

            let properties = e.mem.alloc(0x400);
            for kind in 0..0x40u32 {
                let record = properties + 0x10 * kind;
                e.mem.set_u8(record, kind as u8);
                e.mem.set_u16(record + 8, if kind == 0x19 { 0 } else { 4 });
            }
            e.register_double(MEMBER_GET_TYPE_PROPERTIES, move |_, a| {
                answer(properties + 0x10 * a[0])
            });
            e.register(STRING_LEN, |e, a| answer(e.mem.cstr(a[0]).len() as u32));
            e.register(STRING_COMPARE, |e, a| {
                answer(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
            });
            let log: Log = Rc::new(RefCell::new(Vec::new()));

            let mut slots = Vec::new();
            for slot in [0xcu32, 0x10, 0x14, 0x18, 0x1c] {
                let l = Rc::clone(&log);
                e.register_double(0x0e00_0000 + slot, move |_, a| {
                    l.borrow_mut().push((slot, a[1..].to_vec()));
                    Ret::default()
                });
                slots.push((slot, 0x0e00_0000 + slot));
            }
            let collector = object_with_slots(e, &slots);
            let l = Rc::clone(&log);
            e.register_double(COLLECTOR_ADD_STRING_PTR, move |_, a| {
                l.borrow_mut().push((0xffff, a[1..].to_vec()));
                Ret::default()
            });

            let l = Rc::clone(&log);
            e.register_double(0x0e10_002c, move |_, a| {
                l.borrow_mut().push((0x2c, a[1..].to_vec()));
                answer(a[2] + 0x10)
            });
            let allocator = object_with_slots(e, &[(0x2c, 0x0e10_002c)]);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| answer(router));
            let (_, collector) = (log, collector);

            let next_frame = |e: &mut Engine, size: u32| e.next_stack_local(size);
            let seen: Rc<RefCell<Vec<u32>>> = Rc::default();
            let s = Rc::clone(&seen);
            e.register_double(CLASS_HAS_VTABLE, move |e, a| {
                s.borrow_mut().push(a[1]);
                e.mem.set_u8(a[1], 0);
                answer(a[1])
            });
            let plain = class(e, &[], 0, 8, false);

            let frame = next_frame(e, 0x1c);
            e.call(0x00cf_6030, &args![0xaau32, 0x1000u32, plain, collector]);
            assert_eq!(seen.borrow()[0], frame + 0x10);
            let frame = next_frame(e, 0x1c);
            e.call(0x00cf_60d0, &args![0xaau32, 0x1000u32, plain, collector]);
            assert_eq!(seen.borrow()[1], frame + 0x10);

            let complex_member = member(
                e,
                "c",
                Member {
                    kind: 0x1d,
                    ..PLAIN
                },
            );
            let complex = class(e, &[complex_member], 0, 0x10, false);
            let frame = next_frame(e, 0x28);
            e.call(
                0x00cf_63c0,
                &args![0xaau32, complex, 0x1000u32, 1i32, collector],
            );
            assert_eq!(seen.borrow()[2], frame + 0x20);

            let out = e.mem.alloc(4);
            let frame = next_frame(e, 0x10);
            e.call(0x00cf_6380, &args![out, plain]);
            assert_eq!(e.mem.u8(frame + 0xc), 1);

            let object = e.mem.alloc(0x40);
            let name = member(
                e,
                "name",
                Member {
                    kind: 0x1d,
                    offset: 0x10,
                    ..PLAIN
                },
            );
            let owner = class(e, &[name], 0, 0x40, false);
            let frame = next_frame(e, 0x14);
            e.call(0x00cf_6210, &args![owner, object]);
            assert_eq!(e.mem.u32(frame + 0xc), object + 0x10);

            let text_member = member(
                e,
                "t",
                Member {
                    kind: 0x1d,
                    offset: 0x20,
                    array_size: 1,
                    ..PLAIN
                },
            );
            let owner = class(e, &[text_member], 0, 0x60 - case.word(0) * 4, false);
            let object = e.mem.alloc(0x60);
            let _frame = (next_frame(e, 0x60) + 7) & !7;
            args![object, owner, collector].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkserverprocesshandler_object {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::serialization_and_statistics::hkserverprocesshandler_object;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const FREE: u32 = 0x0040_1030;

    const IARCHIVE_IS_OK: u32 = 0x00dd_90e0;

    const IARCHIVE_READ_ARRAY_GENERIC: u32 = 0x00dd_8fe0;

    const INPUT_OBJECT_CONSTRUCTOR: u32 = 0x00dd_abe0;

    const MAP_CLEANUP: u32 = 0x00a2_9680;

    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;

    const MAP_RESERVE: u32 = 0x00cb_1fe0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const OARCHIVE_IS_OK: u32 = 0x00d6_07e0;

    const OARCHIVE_WRITE_16: u32 = 0x00d6_0920;

    const OARCHIVE_WRITE_32: u32 = 0x00d6_0940;

    const OARCHIVE_WRITE_BYTE: u32 = 0x00d6_05d0;

    const OARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;

    const OUTPUT_OBJECT_CONSTRUCTOR: u32 = 0x00dd_a6e0;

    const REGISTRY_MAKE_PROCESS: u32 = 0x00dd_92f0;

    const ROUTER_CONSUME_COMMANDS: u32 = 0x00dd_9660;

    const ROUTER_OBJECT_CONSTRUCTOR: u32 = 0x00dd_9cc0;

    const ROUTER_REGISTER: u32 = 0x00dd_9600;

    const ROUTER_UNREGISTER: u32 = 0x00dd_95b0;

    const STRING_LEN: u32 = 0x00cb_10d0;

    const EXTERNAL: &[u32] = &[
        MEMORY_ROUTER,
        OARCHIVE_WRITE_32,
        OARCHIVE_WRITE_16,
        OARCHIVE_WRITE_RAW,
        OARCHIVE_WRITE_BYTE,
        OARCHIVE_IS_OK,
        IARCHIVE_READ_ARRAY_GENERIC,
        IARCHIVE_IS_OK,
        STRING_LEN,
        FREE,
        MAP_CLEAR_AND_DEALLOCATE,
        MAP_CLEANUP,
        MAP_RESERVE,
        ROUTER_REGISTER,
        ROUTER_UNREGISTER,
        ROUTER_CONSUME_COMMANDS,
        REGISTRY_MAKE_PROCESS,
        ARRAY_RESERVE_MORE,
        INPUT_OBJECT_CONSTRUCTOR,
        OUTPUT_OBJECT_CONSTRUCTOR,
        ROUTER_OBJECT_CONSTRUCTOR,
    ];

    fn install_allocator(e: &mut Engine) -> (u32, Log) {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let l = Rc::clone(&log);
        e.register_double(0x0b00_0004, move |e, a| {
            l.borrow_mut().push((4, a[1..].to_vec()));
            answer(e.mem.alloc(a[1]))
        });
        let l = Rc::clone(&log);
        e.register_double(0x0b00_0008, move |_, a| {
            l.borrow_mut().push((8, a[1..].to_vec()));
            Ret::default()
        });
        let l = Rc::clone(&log);
        e.register_double(0x0b00_000c, move |e, a| {
            l.borrow_mut().push((0xc, vec![e.mem.u32(a[1])]));
            let size = e.mem.u32(a[1]);
            e.mem.set_u32(a[1], size * 2);
            answer(e.mem.alloc(size * 2))
        });
        let l = Rc::clone(&log);
        e.register_double(0x0b00_0010, move |_, a| {
            l.borrow_mut().push((0x10, a[1..].to_vec()));
            Ret::default()
        });
        let allocator = object_with_slots(
            e,
            &[
                (4, 0x0b00_0004),
                (8, 0x0b00_0008),
                (0xc, 0x0b00_000c),
                (0x10, 0x0b00_0010),
            ],
        );
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| answer(router));
        (allocator, log)
    }

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for (slot, target) in slots {
            e.mem.set_u32(vtable + slot, *target);
        }
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, vtable);
        object
    }

    fn handler_with_processes(e: &mut Engine, ids: &[u32], log: &Log) -> u32 {
        let this = e.mem.alloc(0x60);
        let data = e.mem.alloc(4 * ids.len().max(1) as u32);
        for (i, id) in ids.iter().enumerate() {
            let p = process(e, *id, log);
            e.mem.set_u32(data + 4 * i as u32, p);
        }
        e.mem.set_u32(this + 0x38, data);
        e.mem.set_u32(this + 0x3c, ids.len() as u32);
        e.mem.set_u32(this + 0x40, 8);
        this
    }

    fn process(e: &mut Engine, id: u32, log: &Log) -> u32 {
        let base = 0x0b20_0000 + 0x100 * id;
        e.register_double(base + 4, move |_, _| answer(id));
        let l = Rc::clone(log);
        e.register_double(base + 0x18, move |_, a| {
            l.borrow_mut().push((id, a[1..].to_vec()));
            Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(base, move |_, a| {
            l.borrow_mut().push((0x1000 + id, a[1..].to_vec()));
            Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(base + 0x14, move |_, _| {
            l.borrow_mut().push((0x2000 + id, vec![]));
            Ret::default()
        });
        object_with_slots(
            e,
            &[
                (0, base),
                (4, base + 4),
                (0x14, base + 0x14),
                (0x18, base + 0x18),
            ],
        )
    }

    #[test]
    fn hk_server_process_handler_register_process() {
        Diff::new(entry!(0x00d6_0ca0, hkserverprocesshandler_object::hk_server_process_handler_register_process(u32, u32, u32) -> u32))

            .goes_by_address(&[0x00cb_10d0, 0x00d6_07b0, 0x00d6_0920, 0x00d6_0940])

            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])]).setup(|e,case| {
                e.map(0x0126_9000, 0x1000);
                for address in EXTERNAL {
                    e.register(*address, |_, _| Ret::default());
                }

                let this = e.mem.alloc(0x20);
                e.mem.set_u32(this + 0x10, 0xa4c1);
                let name = e.mem.alloc(16);
                e.mem.set_cstr(name, b"physics");
                let len = if case.word(0) == 2 { 0x10005u32 } else { 7u32 };
                e.register_double(STRING_LEN, move |_, _| answer(len));

                args![this, name, 0x99u32+case.word(0)].to_vec()
            })
            .goes_by_address(&[0x00d6_05d0])
            .run()
            .assert_same();
    }

    #[test]
    fn steps_the_processes_last_first_then_consumes_commands() {
        Diff::new(entry!(
            0x00d6_0dd0,
            hkserverprocesshandler_object::steps_the_processes_last_first_then_consumes_commands(
                u32, f32
            )
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0126_9000, 0x1000);
            for address in EXTERNAL {
                e.register(*address, |_, _| Ret::default());
            }

            let log: Log = Rc::new(RefCell::new(Vec::new()));

            let whole = handler_with_processes(e, &[1, 2, 3], &log);
            let this = whole + 0xc;
            let archive = e.mem.alloc(8);
            e.mem.set_u32(this + 8, archive);
            let step = 0.25f32 + case.word(0) as f32;

            let _frame = e.next_stack_local(0x10);
            args![this, step].to_vec()
        })
        .goes_by_address(&[0x00dd_9660])
        .run()
        .assert_same();
    }

    #[test]
    fn hk_server_process_handler_constructor() {
        Diff::new(entry!(0x00d6_0f30, hkserverprocesshandler_object::hk_server_process_handler_constructor(u32, u32, u32, u32) -> u32))

            .goes_by_address(&[0x00c8_5750,0x00dd_9600,0x00dd_a6e0, 0x00dd_9cc0, 0x00dd_abe0]).allow_nan_payloads()
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case| {
                e.map(0x0126_9000, 0x1000);
                for address in EXTERNAL {
                    e.register(*address, |_, _| Ret::default());
                }

                let (_allocator, _log) = install_allocator(e);
                e.register(INPUT_OBJECT_CONSTRUCTOR, |_, a| answer(a[0]));
                e.register(OUTPUT_OBJECT_CONSTRUCTOR, |_, a| answer(a[0]));
                e.register_double(ROUTER_OBJECT_CONSTRUCTOR, |e, a| {
                    e.mem.set_u32(a[0] + 0x10, a[1]);
                    answer(a[0])
                });
                let this = e.mem.alloc(0x60);

                let source = e.mem.alloc(12);
                for (i, v) in [7u32, 8, 9].iter().enumerate() {
                    e.mem.set_u32(source + 4 * i as u32, *v);
                }
                let commands = e.mem.alloc(12);
                e.mem.set_u32(commands, source);
                e.mem.set_u32(commands + 4, 3);

                let _frame = e.next_stack_local(0x20);
                args![this, commands, 0x1111u32+case.word(0), 0x2222u32].to_vec()
            })
            .goes_by_address(&[0x00cb_1fe0])
            .run()
            .assert_same();
    }
}
mod hksingleton_object {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::serialization_and_statistics::hksingleton_object;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ADD_REFERENCE_LOCK_UNCHECKED: u32 = 0x00c9_03a0;

    const REMOVE_REFERENCE_LOCK_UNCHECKED: u32 = 0x00c9_03b0;

    const STRING_MAP_CONSTRUCTOR: u32 = 0x00d8_7790;

    const STRING_MAP_DESTRUCTOR: u32 = 0x00d8_77d0;

    const STRING_MAP_GET_WITH_DEFAULT: u32 = 0x00d8_7800;

    const STRING_MAP_INSERT: u32 = 0x00d8_74d0;

    fn node(e: &mut Engine, name: &str, next: u32, value: u32) -> (u32, u32) {
        let text = e.mem.alloc(name.len() as u32 + 1);
        e.mem.set_cstr(text, name.as_bytes());
        let variable = e.mem.alloc(4);
        e.mem.set_u32(variable, value);
        let node = e.mem.alloc(0x10);
        e.mem.set_u32(node, text);
        e.mem.set_u32(node + 8, next);
        e.mem.set_u32(node + 0xc, variable);
        (node, variable)
    }

    #[test]
    fn hk_singleton_init_node_populate() {
        Diff::new(entry!(
            0x00cf_6a00,
            hksingleton_object::hk_singleton_init_node_populate(u32, u32)
        ))
        .goes_by_address(&[0x00d8_74d0, 0x00d8_7790, 0x00d8_77d0])
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let map: Rc<RefCell<std::collections::HashMap<Vec<u8>, u32>>> =
                Rc::new(RefCell::new(std::collections::HashMap::new()));
            e.register(STRING_MAP_CONSTRUCTOR, |_, _| Ret::default());
            e.register(STRING_MAP_DESTRUCTOR, |_, _| Ret::default());
            let inserts = Rc::clone(&map);
            e.register_double(STRING_MAP_INSERT, move |e, a| {
                let key = e.mem.cstr(a[1]);
                inserts.borrow_mut().insert(key, a[2]);
                Ret::default()
            });
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |e, a| {
                let key = e.mem.cstr(a[1]);
                Ret {
                    eax: map.borrow().get(&key).copied().unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            e.register(ADD_REFERENCE_LOCK_UNCHECKED, |_, _| Ret::default());
            e.register(REMOVE_REFERENCE_LOCK_UNCHECKED, |_, _| Ret::default());

            let (stream_source, _) = node(e, "stream", 0, 0);
            let (memory_source, _) = node(e, "memory", stream_source, 0x5001);

            let (unknown, _unknown_variable) = node(e, "unknown", 0, 0x7777);
            let (stream, _stream_variable) = node(e, "stream", unknown, 0x6666 + case.word(0));
            let (memory, _memory_variable) = node(e, "memory", stream, 0);

            let _frame = e.next_stack_local(0x18);
            args![memory, memory_source].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_singleton_init_node_depopulate() {
        Diff::new(entry!(
            0x00cf_6a90,
            hksingleton_object::hk_singleton_init_node_depopulate(u32, u32)
        ))
        .goes_by_address(&[0x00d8_74d0, 0x00d8_7790, 0x00d8_77d0])
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let map: Rc<RefCell<std::collections::HashMap<Vec<u8>, u32>>> =
                Rc::new(RefCell::new(std::collections::HashMap::new()));
            e.register(STRING_MAP_CONSTRUCTOR, |_, _| Ret::default());
            e.register(STRING_MAP_DESTRUCTOR, |_, _| Ret::default());
            let inserts = Rc::clone(&map);
            e.register_double(STRING_MAP_INSERT, move |e, a| {
                let key = e.mem.cstr(a[1]);
                inserts.borrow_mut().insert(key, a[2]);
                Ret::default()
            });
            e.register_double(STRING_MAP_GET_WITH_DEFAULT, move |e, a| {
                let key = e.mem.cstr(a[1]);
                Ret {
                    eax: map.borrow().get(&key).copied().unwrap_or(a[2]),
                    ..Ret::default()
                }
            });
            e.register(ADD_REFERENCE_LOCK_UNCHECKED, |_, _| Ret::default());
            e.register(REMOVE_REFERENCE_LOCK_UNCHECKED, |_, _| Ret::default());

            let (memory_source, _) = node(e, "memory", 0, 0x1);
            let (stream_source, _) = node(e, "stream", memory_source, 0x2);

            let (unknown, _unknown_variable) = node(e, "unknown", 0, 0x7777);
            let (stream, _stream_variable) = node(e, "stream", unknown, 0);
            let (memory, _memory_variable) = node(e, "memory", stream, 0x5001 + case.word(0));

            let _frame = e.next_stack_local(0x18);
            args![memory, stream_source].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkstaticclassnameregistry_object {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::serialization_and_statistics::hkstaticclassnameregistry_object;
    const CLASS_GET_NAME: u32 = 0x00d4_6d40;

    const RECOMPUTE_CLASS_MEMBER_OFFSETS: u32 = 0x00db_7a80;

    const STRING_COMPARE: u32 = 0x00cb_0fa0;

    fn registry(e: &mut Engine, names: &[&str]) -> (u32, Vec<u32>) {
        e.register(RECOMPUTE_CLASS_MEMBER_OFFSETS, |_, _| Ret::default());
        e.register(CLASS_GET_NAME, |e, a| Ret {
            eax: e.mem.u32(a[0]),
            ..Ret::default()
        });
        e.register(STRING_COMPARE, |e, a| Ret {
            eax: u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])),
            ..Ret::default()
        });
        let mut classes = Vec::new();
        for name in names {
            let text = e.mem.alloc(name.len() as u32 + 1);
            e.mem.set_cstr(text, name.as_bytes());
            let class = e.mem.alloc(8);
            e.mem.set_u32(class, text);
            classes.push(class);
        }
        let table = e.mem.alloc(4 * classes.len() as u32 + 4);
        for (i, class) in classes.iter().enumerate() {
            e.mem.set_u32(table + 4 * i as u32, *class);
        }
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 8, 0x4e41);
        e.mem.set_u32(this + 0xc, table);
        (this, classes)
    }

    #[test]
    fn hk_static_class_name_registry_get_class_by_name() {
        Diff::new(entry!(0x00db_7ae0, hkstaticclassnameregistry_object::hk_static_class_name_registry_get_class_by_name(Ptr, u32) -> u32))

            .goes_by_address(&[0x00d4_6d40, 0x00cb_0fa0, 0x00db_7a80])
            .max_calls(2000)

            .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])]).setup(|e,case| {
                let (this, _classes) = registry(e, &["hkA", "hkB", "hkB", "hkC"]);
                let wanted = e.mem.alloc(8);
                let name: &[u8] = match case.word(0) {
                    0 => b"hkB",
                    1 => b"hkA",
                    _ => b"hkZ",
                };
                e.mem.set_cstr(wanted, name);

                args![this, wanted].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkstatisticsprocess_object {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::serialization_and_statistics::hkstatisticsprocess_object;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const ARRAY_STREAM_WRITER_CONSTRUCTOR: u32 = 0x00cc_06f0;

    const ARRAY_STREAM_WRITER_DESTRUCTOR: u32 = 0x00cc_0780;

    const FRAME_INFO_CONSTRUCTOR: u32 = 0x00e0_c320;

    const GET_TICKS_PER_SECOND: u32 = 0x00d6_0580;

    const LAYOUT_RULES_COPY: u32 = 0x00dc_1680;

    const MAP_CLEANUP: u32 = 0x00a2_9680;

    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;

    const MAP_RESERVE: u32 = 0x00cb_1fe0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const OARCHIVE_WRITE_32: u32 = 0x00d6_0940;

    const OARCHIVE_WRITE_32U: u32 = 0x00d6_0960;

    const OARCHIVE_WRITE_BYTE: u32 = 0x00d6_05d0;

    const OARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;

    const PROCESS_FACTORY_REGISTER: u32 = 0x00dd_9380;

    const READ_MONITOR_RANGE: u32 = 0x00e0_cd20;

    const STRING_MAP_ARRAY_CONSTRUCTOR: u32 = 0x00e0_f6e0;

    const STRING_MAP_DESTRUCTOR: u32 = 0x00dd_c870;

    const STRING_MAP_ELEMENT_CONSTRUCTOR: u32 = 0x00e0_bf20;

    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;

    const STRING_PTR_DESTRUCTOR: u32 = 0x00cb_0c00;

    const THOUSAND: u32 = 0x0101_7b70;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const WRITE_OBJECT: u32 = 0x00e0_bd40;

    const ALLOCATE_SLOT: u32 = 0x0f00_000c;

    const FREE_SLOT: u32 = 0x0f00_0010;

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    fn logging(e: &mut Engine, log: &Log, address: u32, result: u32) {
        let l = Rc::clone(log);
        e.register_double(address, move |_, a| {
            l.borrow_mut().push((address, a.to_vec()));
            answer(result)
        });
    }

    fn process(e: &mut Engine, items: &[(&[u32], &[u32])]) -> u32 {
        let this = e.mem.alloc(0x60);
        e.mem.set_u32(this + 0xc, 0xa4c1);
        e.mem.set_u32(this + 0x24, 0x4000);
        e.mem.set_u32(this + 0x28, 3);
        let out = e.mem.alloc(16);
        e.mem.set_u32(this + 0x30, out);
        e.mem.set_u32(this + 0x38, 0x8000_0000);
        let list = e.mem.alloc(4 * items.len().max(1) as u32);
        for (i, (starts, ends)) in items.iter().enumerate() {
            let item = e.mem.alloc(0x40);
            let first = array_of_words(e, starts);
            let second = array_of_words(e, ends);

            for (at, source) in [(item + 8, first), (item + 0x2c, second)] {
                for offset in [0, 4, 8] {
                    let word = e.mem.u32(source + offset);
                    e.mem.set_u32(at + offset, word);
                }
            }
            e.mem.set_u32(list + 4 * i as u32, item);
        }
        e.mem.set_u32(this + 0x18, list);
        e.mem.set_u32(this + 0x1c, items.len() as u32);
        this
    }

    fn array_of_words(e: &mut Engine, words: &[u32]) -> u32 {
        let array = e.mem.alloc(12);
        let data = e.mem.alloc(4 * words.len().max(1) as u32);
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *word);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, words.len() as u32);
        e.mem.set_u32(array + 8, 0x8000_0000 | words.len() as u32);
        array
    }

    #[test]
    fn hk_statistics_process_step() {
        Diff::new(entry!(
            0x00dd_c1c0,
            hkstatisticsprocess_object::hk_statistics_process_step(Ptr, f32)
        ))
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0101_7000, 0x1000);
            e.map(0x0126_8000, 0x2000);
            e.mem.set_f64(THOUSAND, 1000.0);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let l = Rc::clone(&log);
            e.register_double(ALLOCATE_SLOT, move |e, a| {
                let requested = e.mem.u32(a[1]);
                l.borrow_mut().push((ALLOCATE_SLOT, vec![requested]));
                e.mem.set_u32(a[1], requested + 4);
                answer(e.mem.alloc(requested + 4))
            });
            let l = Rc::clone(&log);
            e.register_double(FREE_SLOT, move |_, a| {
                l.borrow_mut().push((FREE_SLOT, a[1..].to_vec()));
                Ret::default()
            });
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0xc, ALLOCATE_SLOT);
            e.mem.set_u32(vtable + 0x10, FREE_SLOT);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| answer(router));

            let l = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                l.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                let (array, element_size) = (a[1], a[2]);
                let size = e.mem.u32(array + 4);
                let capacity = (size * 2).max(1);
                let data = e.mem.alloc(capacity * element_size);
                if size > 0 {
                    let old = e.mem.u32(array);
                    let kept = e.mem.bytes(old, size * element_size);
                    e.mem.write(data, &kept);
                }
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 8, capacity);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(STRING_MAP_ARRAY_CONSTRUCTOR, move |e, a| {
                l.borrow_mut()
                    .push((STRING_MAP_ARRAY_CONSTRUCTOR, a.to_vec()));
                e.mem.set_u32(a[0], 0);
                e.mem.set_u32(a[0] + 4, 0);
                e.mem.set_u32(a[0] + 8, 0x8000_0000);
                answer(a[0])
            });
            for address in [
                FRAME_INFO_CONSTRUCTOR,
                GET_TICKS_PER_SECOND,
                ARRAY_STREAM_WRITER_CONSTRUCTOR,
                ARRAY_STREAM_WRITER_DESTRUCTOR,
                LAYOUT_RULES_COPY,
                WRITE_OBJECT,
                ARRAY_RESERVE,
                MAP_RESERVE,
                MAP_CLEAR_AND_DEALLOCATE,
                MAP_CLEANUP,
                STRING_MAP_ELEMENT_CONSTRUCTOR,
                READ_MONITOR_RANGE,
                STRING_PTR_ASSIGN,
                STRING_PTR_DESTRUCTOR,
                STRING_MAP_DESTRUCTOR,
                OARCHIVE_WRITE_32U,
                OARCHIVE_WRITE_32,
                OARCHIVE_WRITE_RAW,
                OARCHIVE_WRITE_BYTE,
                PROCESS_FACTORY_REGISTER,
                TLS_GET_VALUE,
            ] {
                logging(e, &log, address, 0);
            }
            let this = process(e, &[]);
            e.mem.set_u32(this + 0xc, 0);
            args![this, case.word(0) as f32].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkserializeutil_query {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::serialization_and_statistics::hkserializeutil_query;
    use std::cell::RefCell;
    use std::rc::Rc;
    const APPLY_PATCHES: u32 = 0x00db_a0d0;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const CLASS_GET_DESCRIBED_VERSION: u32 = 0x00d4_7120;

    const CRT_MEMSET: u32 = 0x00ec_61c0;

    const CURRENT_CONTENTS_VERSION: u32 = 0x010c_f830;

    const CURRENT_VERSION: u32 = 0x00dc_0fb0;

    const DATA_CLASS_DESTRUCTOR: u32 = 0x00db_a660;

    const DATA_CLASS_GET_NAME: u32 = 0x00db_a680;

    const DATA_OBJECT_CONSTRUCTOR: u32 = 0x00db_a760;

    const DATA_OBJECT_COPY_CONSTRUCTOR: u32 = 0x00db_a780;

    const DATA_OBJECT_DESTRUCTOR: u32 = 0x00db_a7f0;

    const DATA_OBJECT_GET_CLASS: u32 = 0x00db_a850;

    const DATA_OBJECT_GET_HANDLE: u32 = 0x00db_a810;

    const DATA_OBJECT_IS_NULL: u32 = 0x00db_a980;

    const DEPRECATED_LOADER_SINGLETON: u32 = 0x0126_9b74;

    const DICT_CONSTRUCTOR: u32 = 0x00dc_8030;

    const DICT_DESTRUCTOR: u32 = 0x00dc_8080;

    const DICT_GET_CONTENTS: u32 = 0x00dc_72a0;

    const ISTREAM_CONSTRUCTOR: u32 = 0x00dc_c6a0;

    const ISTREAM_DESTRUCTOR: u32 = 0x00dc_c160;

    const KEY_CLASS_VERSION: u32 = 0x010c_fa58;

    const KEY_CONTENTS_VERSION: u32 = 0x010c_fa48;

    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1cb0;

    const MEMORY_COMPARE: u32 = 0x00cb_1290;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEMORY_SET: u32 = 0x00cb_1280;

    const MEM_UTIL_COPY: u32 = 0x00d2_caa0;

    const MEM_UTIL_SET: u32 = 0x00d2_cab0;

    const MESSAGE_STREAM_NOT_OK: u32 = 0x010c_fab8;

    const MESSAGE_STREAM_NULL: u32 = 0x010c_facc;

    const MESSAGE_UNABLE_TO_DETECT: u32 = 0x010c_fa94;

    const MESSAGE_WRONG_PLATFORM: u32 = 0x010c_f9d8;

    const NATIVE_PACKFILE_LOAD: u32 = 0x00dc_0cd0;

    const PATCH_MANAGER_GET_UID: u32 = 0x00db_7dd0;

    const PATCH_MANAGER_SINGLETON: u32 = 0x0126_9b70;

    const PLATFORM_LAYOUT_RULES: u32 = 0x011b_7b88;

    const RECOMPUTE_PATCH_DEPENDENCIES: u32 = 0x00db_8670;

    const REGISTRIES_SINGLETON: u32 = 0x0126_8b08;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const STRING_BUF_CONSTRUCTOR: u32 = 0x00d6_1a50;

    const STRING_CHR: u32 = 0x00cb_1140;

    const STRING_COMPARE: u32 = 0x00cb_0fa0;

    const STRING_LEN: u32 = 0x00cb_10d0;

    const STRING_MAP_CONSTRUCTOR: u32 = 0x00d8_7790;

    const STRING_MAP_DESTRUCTOR: u32 = 0x00d8_77d0;

    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;

    const STRING_PTR_CONSTRUCTOR: u32 = 0x00cb_0a60;

    const STRING_PTR_DESTRUCTOR: u32 = 0x00cb_0c00;

    const STRING_PTR_PRINTF: u32 = 0x00cb_0c70;

    const STRING_PTR_SET: u32 = 0x00cb_0c50;

    const STRING_STR: u32 = 0x00cb_1130;

    const STRING_TO_INT: u32 = 0x00cb_10f0;

    const TAGFILE_READER_CONSTRUCTOR: u32 = 0x00dc_5d30;

    const TAGFILE_READER_DETECT_FORMAT: u32 = 0x00dc_ca60;

    const TAGFILE_READER_LOAD: u32 = 0x00dc_5d50;

    const TAGFILE_WRITER_SAVE_SLOT: u32 = TAGFILE_WRITER_VTABLE + 0xc;

    const TAG_PACKFILE_OPEN: u32 = 0x010c_fa68;

    const TAG_PACKFILE_OPEN_CLOSE: u32 = 0x010c_fa74;

    const TAG_PACKFILE_OPEN_SPACE: u32 = 0x010c_fa84;

    const TO_OBJECT_WITH_REGISTRY: u32 = 0x00dc_32c0;

    const TO_RESOURCE_WITH_REGISTRY: u32 = 0x00dc_3300;

    const TYPE_INFO_REGISTRY_MERGE: u32 = 0x00d4_7970;

    const VERSION_3_0_0: u32 = 0x010c_fa28;

    const VERSION_3_1_0: u32 = 0x010c_fa3c;

    const VERSION_ERROR: u32 = 0x010c_fa34;

    const WORLD_CONSTRUCTOR: u32 = 0x00db_b360;

    const WORLD_DESTRUCTOR: u32 = 0x00db_b3f0;

    const WORLD_GET_CONTENTS: u32 = 0x00db_b620;

    const WORLD_SET_CLASS_REGISTRY: u32 = 0x00db_b490;

    const WORLD_SET_CONTENTS: u32 = 0x00db_b730;

    const WORLD_WRAP_OBJECT: u32 = 0x00db_b4f0;

    const TAGFILE_WRITER_VTABLE: u32 = 0x010c_f9c8;

    const EXTERNAL: &[u32] = &[
        MEMORY_ROUTER,
        STRING_PTR_CONSTRUCTOR,
        STRING_PTR_DESTRUCTOR,
        STRING_PTR_ASSIGN,
        STRING_PTR_SET,
        STRING_PTR_PRINTF,
        STRING_STR,
        STRING_LEN,
        STRING_CHR,
        STRING_COMPARE,
        MEMORY_COMPARE,
        MEMORY_SET,
        STRING_TO_INT,
        MEM_UTIL_SET,
        MEM_UTIL_COPY,
        CRT_MEMSET,
        STRING_BUF_CONSTRUCTOR,
        ARRAY_RESERVE,
        REMOVE_REFERENCE,
        STRING_MAP_CONSTRUCTOR,
        STRING_MAP_DESTRUCTOR,
        TYPE_INFO_REGISTRY_MERGE,
        CURRENT_VERSION,
        NATIVE_PACKFILE_LOAD,
        TAGFILE_READER_CONSTRUCTOR,
        TAGFILE_READER_LOAD,
        TAGFILE_READER_DETECT_FORMAT,
        WORLD_CONSTRUCTOR,
        WORLD_DESTRUCTOR,
        WORLD_SET_CONTENTS,
        WORLD_GET_CONTENTS,
        WORLD_SET_CLASS_REGISTRY,
        WORLD_WRAP_OBJECT,
        DICT_CONSTRUCTOR,
        DICT_DESTRUCTOR,
        DICT_GET_CONTENTS,
        DATA_OBJECT_CONSTRUCTOR,
        DATA_OBJECT_COPY_CONSTRUCTOR,
        DATA_OBJECT_DESTRUCTOR,
        DATA_OBJECT_IS_NULL,
        DATA_OBJECT_GET_CLASS,
        DATA_OBJECT_GET_HANDLE,
        DATA_CLASS_DESTRUCTOR,
        DATA_CLASS_GET_NAME,
        TO_OBJECT_WITH_REGISTRY,
        TO_RESOURCE_WITH_REGISTRY,
        CLASS_GET_DESCRIBED_VERSION,
        RECOMPUTE_PATCH_DEPENDENCIES,
        PATCH_MANAGER_GET_UID,
        APPLY_PATCHES,
        MAP_GET_WITH_DEFAULT,
        ISTREAM_CONSTRUCTOR,
        ISTREAM_DESTRUCTOR,
    ];

    const SAVE_DOUBLE: u32 = 0x0a50_0000;

    const STRINGS: &[(u32, &str)] = &[
        (VERSION_3_0_0, "Havok-3.0.0"),
        (VERSION_3_1_0, "Havok-3.1.0"),
        (VERSION_ERROR, "error"),
        (KEY_CLASS_VERSION, "classversion"),
        (KEY_CONTENTS_VERSION, "contentsversion"),
        (TAG_PACKFILE_OPEN, "<hkpackfile"),
        (TAG_PACKFILE_OPEN_SPACE, "<hkpackfile "),
        (TAG_PACKFILE_OPEN_CLOSE, "<hkpackfile>"),
        (CURRENT_CONTENTS_VERSION, "Havok-7.1.0-r1"),
        (
            MESSAGE_UNABLE_TO_DETECT,
            "Unable to detect format from stream",
        ),
        (MESSAGE_STREAM_NOT_OK, "Stream is not ok"),
        (MESSAGE_STREAM_NULL, "Stream pointer is null"),
        (MESSAGE_WRONG_PLATFORM, "Wrong platform for packfile"),
    ];

    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    fn clear_word(e: &mut Engine, a: &[u32]) -> Ret {
        e.mem.set_u32(a[0], 0);
        answer(a[0])
    }

    fn install_router(e: &mut Engine) -> Frees {
        let frees: Frees = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&frees);
        e.register_double(ALLOCATOR_FREE, move |_, a| {
            log.borrow_mut().push([a[1], a[2]]);
            Ret::default()
        });
        let allocator = object_with_slots(e, &[(0x10, ALLOCATOR_FREE)]);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0xc, allocator);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| answer(router));
        frees
    }

    fn install_singletons(e: &mut Engine) -> u32 {
        let class_registry = object_with_slots(e, &[(0x10, CLASS_REGISTRY_LOOKUP)]);
        e.register_double(CLASS_REGISTRY_LOOKUP, |_, _| answer(0));
        e.register(REGISTRIES_SLOTS + 0xc, |_, _| answer(0x7001));
        e.register_double(REGISTRIES_SLOTS + 0x10, move |_, _| answer(class_registry));
        let registries = object_with_slots(
            e,
            &[
                (0xc, REGISTRIES_SLOTS + 0xc),
                (0x10, REGISTRIES_SLOTS + 0x10),
            ],
        );
        e.mem.set_u32(REGISTRIES_SINGLETON, registries);
        for slot in [0x10, 0x14, 0x18] {
            e.register_double(DEPRECATED_SLOTS + slot, move |_, _| answer(0xd000 + slot));
        }
        let deprecated = object_with_slots(
            e,
            &[
                (0x10, DEPRECATED_SLOTS + 0x10),
                (0x14, DEPRECATED_SLOTS + 0x14),
                (0x18, DEPRECATED_SLOTS + 0x18),
            ],
        );
        e.mem.set_u32(DEPRECATED_LOADER_SINGLETON, deprecated);
        e.mem.set_u32(PATCH_MANAGER_SINGLETON, 0x7002);
        class_registry
    }

    fn mem_cmp(e: &mut Engine, a: &[u32]) -> Ret {
        let (x, y) = (e.mem.bytes(a[0], a[2]), e.mem.bytes(a[1], a[2]));
        answer(u32::from(x != y))
    }

    fn mem_copy(e: &mut Engine, a: &[u32]) -> Ret {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        answer(a[0])
    }

    fn mem_set(e: &mut Engine, a: &[u32]) -> Ret {
        e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
        answer(a[0])
    }

    fn next_frame(e: &mut Engine, size: u32) -> u32 {
        e.next_stack_local(size)
    }

    fn store_first_word(e: &mut Engine, a: &[u32]) -> Ret {
        e.mem.set_u32(a[0], a[1]);
        answer(a[0])
    }

    fn str_chr(e: &mut Engine, a: &[u32]) -> Ret {
        let text = e.mem.cstr(a[0]);
        let at = text.iter().position(|c| u32::from(*c) == a[1]);
        answer(at.map_or(0, |i| a[0] + i as u32))
    }

    fn str_cmp(e: &mut Engine, a: &[u32]) -> Ret {
        answer(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
    }

    fn str_len(e: &mut Engine, a: &[u32]) -> Ret {
        answer(e.mem.cstr(a[0]).len() as u32)
    }

    fn str_str(e: &mut Engine, a: &[u32]) -> Ret {
        let haystack = e.mem.cstr(a[0]);
        let needle = e.mem.cstr(a[1]);
        let at = haystack
            .windows(needle.len())
            .position(|window| window == needle.as_slice());
        answer(at.map_or(0, |i| a[0] + i as u32))
    }

    fn stream(e: &mut Engine, data: &[u8], ok: bool, seekable: bool) -> u32 {
        let state = Rc::new(RefCell::new(StreamState {
            data: data.to_vec(),
            position: 0,
            ok,
            seekable,
        }));
        let slots: [u32; 7] = [0xc, 0x10, 0x1c, 0x20, 0x24, 0x28, 0x2c];
        let table: Vec<(u32, u32)> = slots.iter().map(|s| (*s, STREAM_SLOTS + s)).collect();
        let object = object_with_slots(e, &table);
        let s = Rc::clone(&state);
        e.register_double(STREAM_SLOTS + 0xc, move |e, a| {
            e.mem.set_u8(a[1], u8::from(s.borrow().ok));
            answer(a[1])
        });
        let s = Rc::clone(&state);
        e.register_double(STREAM_SLOTS + 0x10, move |e, a| {
            let mut st = s.borrow_mut();
            let count = (a[2] as usize).min(st.data.len() - st.position);
            let chunk = st.data[st.position..st.position + count].to_vec();
            e.mem.write(a[1], &chunk);
            st.position += count;
            answer(count as u32)
        });
        e.register(STREAM_SLOTS + 0x1c, zero);
        let s = Rc::clone(&state);
        e.register_double(STREAM_SLOTS + 0x20, move |_, _| {
            s.borrow_mut().position = 0;
            Ret::default()
        });
        let s = Rc::clone(&state);
        e.register_double(STREAM_SLOTS + 0x24, move |e, a| {
            e.mem.set_u8(a[1], u8::from(s.borrow().seekable));
            answer(a[1])
        });
        let s = Rc::clone(&state);
        e.register_double(STREAM_SLOTS + 0x28, move |_, a| {
            let mut st = s.borrow_mut();
            st.position = if a[2] == 2 {
                st.data.len()
            } else {
                a[1] as usize
            };
            Ret::default()
        });
        let s = Rc::clone(&state);
        e.register_double(STREAM_SLOTS + 0x2c, move |_, _| {
            answer(s.borrow().position as u32)
        });
        object
    }

    fn string_ptr_assign(e: &mut Engine, a: &[u32]) -> Ret {
        if a[1] == 0 {
            e.mem.set_u32(a[0], 0);
        } else {
            let text = e.mem.cstr(a[1]);
            let copy = e.mem.alloc(text.len() as u32 + 1);
            e.mem.set_cstr(copy, &text);
            e.mem.set_u32(a[0], copy | 1);
        }
        Ret::default()
    }

    fn string_ptr_set(e: &mut Engine, a: &[u32]) -> Ret {
        let text = e.mem.bytes(a[1], a[2]);
        let copy = e.mem.alloc(a[2] + 1);
        e.mem.set_cstr(copy, &text);
        e.mem.set_u32(a[0], copy | 1);
        Ret::default()
    }

    fn text(e: &mut Engine, s: &str) -> u32 {
        let at = e.mem.alloc(s.len() as u32 + 1);
        e.mem.set_cstr(at, s.as_bytes());
        at
    }

    fn to_int(e: &mut Engine, a: &[u32]) -> Ret {
        let text = String::from_utf8(e.mem.cstr(a[0])).unwrap();
        answer(text.trim().parse::<i32>().map_or(a[1], |n| n as u32))
    }

    fn zero(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }

    const ALLOCATOR_FREE: u32 = 0x0a60_0010;

    const CLASS_REGISTRY_LOOKUP: u32 = 0x0a40_0010;

    const DEPRECATED_SLOTS: u32 = 0x0a30_0000;

    type Frees = Rc<RefCell<Vec<[u32; 2]>>>;

    const REGISTRIES_SLOTS: u32 = 0x0a20_0000;

    const STREAM_SLOTS: u32 = 0x0a00_0000;

    struct StreamState {
        data: Vec<u8>,
        position: usize,
        ok: bool,
        seekable: bool,
    }

    fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for (slot, target) in slots {
            e.mem.set_u32(vtable + slot, *target);
        }
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, vtable);
        object
    }

    #[test]
    fn hk_serialize_util_detect_format() {
        Diff::new(entry!(
            0x00d4_8af0,
            hkserializeutil_query::hk_serialize_util_detect_format(u32, u32)
        ))
        .goes_by_address(&[
            0x00d2_cab0,
            0x00cb_1280,
            0x00cb_1130,
            0x00cb_0c10,
            0x00d4_83a0,
            0x00ec_61c0,
        ])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x010c_f000, 0x1000);
            e.map(0x011b_7000, 0x1000);
            e.map(0x0126_8000, 0x2000);
            for address in EXTERNAL {
                e.register(*address, zero);
            }
            e.register(STRING_STR, str_str);
            e.register(STRING_LEN, str_len);
            e.register(STRING_CHR, str_chr);
            e.register(STRING_COMPARE, str_cmp);
            e.register(MEMORY_COMPARE, mem_cmp);
            e.register(MEMORY_SET, mem_set);
            e.register(MEM_UTIL_SET, mem_set);
            e.register(CRT_MEMSET, mem_set);
            e.register(MEM_UTIL_COPY, mem_copy);
            e.register(STRING_TO_INT, to_int);
            e.register(STRING_PTR_CONSTRUCTOR, clear_word);
            e.register(STRING_PTR_ASSIGN, string_ptr_assign);
            e.register(STRING_PTR_SET, string_ptr_set);
            e.register(STRING_BUF_CONSTRUCTOR, store_first_word);
            for (address, text) in STRINGS {
                e.mem.set_cstr(*address, text.as_bytes());
            }
            e.mem.write(PLATFORM_LAYOUT_RULES, &[1, 2, 3, 4]);

            install_singletons(e);
            install_router(e);
            let current = text(e, "Havok-7.1.0-r1");
            e.register_double(CURRENT_VERSION, move |_, _| answer(current));
            e.mem.set_u32(TAGFILE_WRITER_SAVE_SLOT, SAVE_DOUBLE);
            e.register(SAVE_DOUBLE, |_, _| answer(0));
            e.register(WORLD_GET_CONTENTS, |_, a| answer(a[1]));

            let _frame = next_frame(e, 8);
            e.call(0x00d4_8560, &args![0x10u32, 0x20u32, 0x30u32]);

            let _frame = next_frame(e, 0x54);
            e.call(
                0x00d4_85a0,
                &args![0x1111u32, 0x2222u32, 0x3333u32, 0x4444u32, 0x5555u32],
            );

            let source = stream(e, &[case.word(0) as u8; 8], true, true);
            let result = e.mem.alloc(12);
            let _frame = next_frame(e, 0x164);
            args![source, result].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkserverprocesshandler_sdk {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::serialization_and_statistics::hkserverprocesshandler_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const FREE: u32 = 0x0040_1030;

    const IARCHIVE_IS_OK: u32 = 0x00dd_90e0;

    const IARCHIVE_READ_ARRAY_GENERIC: u32 = 0x00dd_8fe0;

    const INPUT_OBJECT_CONSTRUCTOR: u32 = 0x00dd_abe0;

    const MAP_CLEANUP: u32 = 0x00a2_9680;

    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;

    const MAP_RESERVE: u32 = 0x00cb_1fe0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const OARCHIVE_IS_OK: u32 = 0x00d6_07e0;

    const OARCHIVE_WRITE_16: u32 = 0x00d6_0920;

    const OARCHIVE_WRITE_32: u32 = 0x00d6_0940;

    const OARCHIVE_WRITE_BYTE: u32 = 0x00d6_05d0;

    const OARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;

    const OUTPUT_OBJECT_CONSTRUCTOR: u32 = 0x00dd_a6e0;

    const REGISTRY_MAKE_PROCESS: u32 = 0x00dd_92f0;

    const ROUTER_CONSUME_COMMANDS: u32 = 0x00dd_9660;

    const ROUTER_OBJECT_CONSTRUCTOR: u32 = 0x00dd_9cc0;

    const ROUTER_REGISTER: u32 = 0x00dd_9600;

    const ROUTER_UNREGISTER: u32 = 0x00dd_95b0;

    const STRING_LEN: u32 = 0x00cb_10d0;

    const PROCESS_REGISTRY: u32 = 0x0126_9cd0;

    const EXTERNAL: &[u32] = &[
        MEMORY_ROUTER,
        OARCHIVE_WRITE_32,
        OARCHIVE_WRITE_16,
        OARCHIVE_WRITE_RAW,
        OARCHIVE_WRITE_BYTE,
        OARCHIVE_IS_OK,
        IARCHIVE_READ_ARRAY_GENERIC,
        IARCHIVE_IS_OK,
        STRING_LEN,
        FREE,
        MAP_CLEAR_AND_DEALLOCATE,
        MAP_CLEANUP,
        MAP_RESERVE,
        ROUTER_REGISTER,
        ROUTER_UNREGISTER,
        ROUTER_CONSUME_COMMANDS,
        REGISTRY_MAKE_PROCESS,
        ARRAY_RESERVE_MORE,
        INPUT_OBJECT_CONSTRUCTOR,
        OUTPUT_OBJECT_CONSTRUCTOR,
        ROUTER_OBJECT_CONSTRUCTOR,
    ];

    fn consume_setup(e: &mut Engine, ok: bool) -> (u32, u32, Log) {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        for slot in [0x14u32, 0x18] {
            let l = Rc::clone(&log);
            e.register_double(0x0b10_0000 + slot, move |_, a| {
                l.borrow_mut().push((slot, a[1..].to_vec()));
                Ret::default()
            });
        }
        let handler = object_with_slots(e, &[(0x14, 0x0b10_0014), (0x18, 0x0b10_0018)]);

        let this = handler + 4;
        let archive = e.mem.alloc(8);
        e.mem.set_u32(this + 8, archive);
        e.register_double(IARCHIVE_READ_ARRAY_GENERIC, |e, a| {
            e.mem.set_u32(a[1], 0x1234_5678);
            Ret::default()
        });
        e.register_double(IARCHIVE_IS_OK, move |e, a| {
            e.mem.set_u8(a[1], u8::from(ok));
            answer(a[1])
        });
        (this, archive, log)
    }

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for (slot, target) in slots {
            e.mem.set_u32(vtable + slot, *target);
        }
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, vtable);
        object
    }

    #[test]
    fn hk_server_process_handler_consume_command() {
        Diff::new(entry!(
            0x00d6_0c10,
            hkserverprocesshandler_sdk::hk_server_process_handler_consume_command(u32, u8)
        ))
        .goes_by_address(&[0x00dd_90e0])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0126_9000, 0x1000);
            for address in EXTERNAL {
                e.register(*address, |_, _| Ret::default());
            }

            let (this, _, _log) = consume_setup(e, false);
            args![this, 0xc2u32 + case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00dd_8fe0])
        .run()
        .assert_same();
    }

    #[test]
    fn registers_every_known_process_name_with_its_index() {
        Diff::new(entry!(0x00d6_0d80, hkserverprocesshandler_sdk::registers_every_known_process_name_with_its_index(u32) -> u32)).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0126_9000, 0x1000);
        for address in EXTERNAL {
            e.register(*address, |_, _| Ret::default());
        }

        let seen: Log = Rc::new(RefCell::new(Vec::new()));
        let l = Rc::clone(&seen);
        e.register_double(0x0b30_0004, move |_, a| {
            l.borrow_mut().push((0, a[1..].to_vec()));
            Ret::default()
        });
        let this = object_with_slots(e, &[(0, 0)]);
        let handler_part = object_with_slots(e, &[(4, 0x0b30_0004)]);

        let vtable = e.mem.u32(handler_part);
        e.mem.set_u32(this + 8, vtable);

        let registry = e.mem.alloc(0x20);
        let entries = e.mem.alloc(36);
        for (i, name) in [0xa001u32, 0xb000, 0xc001].iter().enumerate() {
            e.mem.set_u32(entries + 12 * i as u32, *name);
        }
        e.mem.set_u32(registry + 0xc, entries);
        e.mem.set_u32(registry + 0x10, 3-case.word(0));
        e.mem.set_u32(PROCESS_REGISTRY, registry);
args![this].to_vec()
}).run().assert_same();
    }
}
mod hksocket_sdk {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::serialization_and_statistics::hksocket_sdk;
    use engine_typed::havok::HAVOK;
    use std::cell::RefCell;
    use std::rc::Rc;
    const NETWORK_INIT: u32 = 0x011b_3de8;

    fn socket_with_adapter(e: &mut Engine, answers: &'static [i32]) -> (u32, Calls) {
        let calls: Calls = Rc::new(RefCell::new(Vec::new()));
        for slot in [0x14u32, 0x18] {
            let log = Rc::clone(&calls);
            let mut next = 0;
            e.register_double(0x0c00_0000 + slot, move |_, a| {
                log.borrow_mut().push((a[1], a[2]));
                let n = answers.get(next).copied().unwrap_or(0);
                next += 1;
                Ret {
                    eax: n as u32,
                    ..Ret::default()
                }
            });
        }
        e.register_double(0x0c00_000c, |e, a| {
            e.mem.set_u8(a[1], 1);
            Ret::default()
        });
        let vtable = e.mem.alloc(0x20);
        for slot in [0xcu32, 0x14, 0x18] {
            e.mem.set_u32(vtable + slot, 0x0c00_0000 + slot);
        }
        let socket = e.mem.alloc(0x40);
        e.mem.set_u32(socket, vtable);
        let adapter = e.mem.alloc(0x10);
        e.mem.set_u32(adapter + 8, socket);
        (adapter, calls)
    }

    type Calls = Rc<RefCell<Vec<(u32, u32)>>>;

    #[test]
    fn hk_socket_reader_adapter_read() {
        Diff::new(
            entry!(0x00d2_b740, hksocket_sdk::hk_socket_reader_adapter_read(u32, u32, i32) -> i32),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let (adapter, _calls) = socket_with_adapter(e, &[3, 5, 2]);
            args![adapter, 0x1000u32, 10i32 - case.word(0) as i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_socket_writer_adapter_write() {
        Diff::new(
            entry!(0x00d2_b7b0, hksocket_sdk::hk_socket_writer_adapter_write(u32, u32, i32) -> i32),
        )
        .family(&HAVOK)
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            let (adapter, _calls) = socket_with_adapter(e, &[6, 0]);
            args![adapter, 0x2000u32, 9i32 - case.word(0) as i32].to_vec()
        })
        .run()
        .assert_same();
    }

    #[test]
    fn hk_socket_constructor() {
        Diff::new(entry!(0x00d2_b850, hksocket_sdk::hk_socket_constructor(Ptr) -> Ptr))
            .family(&HAVOK)
            .allow_nan_payloads()
            .max_calls(2000)
            .inputs(&[engine_core::typed::diff::Input::Flag])
            .setup(|e, case| {
                e.map(0x0126_8000, 0x1000);
                e.map(0x011b_3000, 0x1000);
                let this = e.mem.alloc(0x24);
                let started: Rc<RefCell<u32>> = Rc::new(RefCell::new(0));
                let count = Rc::clone(&started);
                e.register_double(0x0c20_0000 + 4 * case.word(0), move |_, _| {
                    *count.borrow_mut() += 1;
                    Ret::default()
                });
                e.mem.set_u32(NETWORK_INIT, 0x0c20_0000 + 4 * case.word(0));
                args![this].to_vec()
            })
            .run()
            .assert_same();
    }
}
mod hkstaticclassnameregistry_sdk {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::serialization_and_statistics::hkstaticclassnameregistry_sdk;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const CLASS_GET_NAME: u32 = 0x00d4_6d40;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const RECOMPUTE_CLASS_MEMBER_OFFSETS: u32 = 0x00db_7a80;

    const STRING_COMPARE: u32 = 0x00cb_0fa0;

    fn array_of(e: &mut Engine, words: &[u32], capacity: u32) -> u32 {
        let array = e.mem.alloc(12);
        let data = e.mem.alloc(4 * capacity.max(1));
        for (i, word) in words.iter().enumerate() {
            e.mem.set_u32(data + 4 * i as u32, *word);
        }
        e.mem.set_u32(array, data);
        e.mem.set_u32(array + 4, words.len() as u32);
        e.mem.set_u32(array + 8, capacity);
        array
    }

    fn install_reserve(e: &mut Engine) -> Rc<RefCell<Vec<Vec<u32>>>> {
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, 0xa11c);
        e.register_double(MEMORY_ROUTER, move |_, _| Ret {
            eax: router,
            ..Ret::default()
        });
        let log = Rc::new(RefCell::new(Vec::new()));
        let calls = Rc::clone(&log);
        e.register_double(ARRAY_RESERVE, move |e, a| {
            calls.borrow_mut().push(a.to_vec());
            let (array, count) = (a[1], a[2]);
            let data = e.mem.alloc(count * 4);
            let size = e.mem.u32(array + 4);
            let old = e.mem.u32(array);
            for i in 0..size {
                let word = e.mem.u32(old + 4 * i);
                e.mem.set_u32(data + 4 * i, word);
            }
            e.mem.set_u32(array, data);
            e.mem.set_u32(array + 8, count);
            Ret::default()
        });
        log
    }

    fn registry(e: &mut Engine, names: &[&str]) -> (u32, Vec<u32>) {
        e.register(RECOMPUTE_CLASS_MEMBER_OFFSETS, |_, _| Ret::default());
        e.register(CLASS_GET_NAME, |e, a| Ret {
            eax: e.mem.u32(a[0]),
            ..Ret::default()
        });
        e.register(STRING_COMPARE, |e, a| Ret {
            eax: u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])),
            ..Ret::default()
        });
        let mut classes = Vec::new();
        for name in names {
            let text = e.mem.alloc(name.len() as u32 + 1);
            e.mem.set_cstr(text, name.as_bytes());
            let class = e.mem.alloc(8);
            e.mem.set_u32(class, text);
            classes.push(class);
        }
        let table = e.mem.alloc(4 * classes.len() as u32 + 4);
        for (i, class) in classes.iter().enumerate() {
            e.mem.set_u32(table + 4 * i as u32, *class);
        }
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this + 8, 0x4e41);
        e.mem.set_u32(this + 0xc, table);
        (this, classes)
    }

    #[test]
    fn hk_static_class_name_registry_get_classes() {
        Diff::new(entry!(
            0x00db_7b70,
            hkstaticclassnameregistry_sdk::hk_static_class_name_registry_get_classes(Ptr, u32)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00db_7a80, 0x00c9_08c0])
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            let _reserves = install_reserve(e);
            let (this, _) = if case.word(0) == 2 {
                registry(e, &["hkA", "hkB", "hkC"])
            } else {
                registry(e, &[])
            };
            let out = array_of(e, &[7 + u32::from(case.word(0) == 1)], 1);
            args![this, out].to_vec()
        })
        .run()
        .assert_same();
    }
}
mod hkserializeutil_service {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::serialization_and_statistics::hkserializeutil_service;
    use std::cell::RefCell;
    use std::rc::Rc;
    const APPLY_PATCHES: u32 = 0x00db_a0d0;

    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const CLASS_GET_DESCRIBED_VERSION: u32 = 0x00d4_7120;

    const CRT_MEMSET: u32 = 0x00ec_61c0;

    const CURRENT_CONTENTS_VERSION: u32 = 0x010c_f830;

    const CURRENT_VERSION: u32 = 0x00dc_0fb0;

    const DATA_CLASS_DESTRUCTOR: u32 = 0x00db_a660;

    const DATA_CLASS_GET_NAME: u32 = 0x00db_a680;

    const DATA_OBJECT_CONSTRUCTOR: u32 = 0x00db_a760;

    const DATA_OBJECT_COPY_CONSTRUCTOR: u32 = 0x00db_a780;

    const DATA_OBJECT_DESTRUCTOR: u32 = 0x00db_a7f0;

    const DATA_OBJECT_GET_CLASS: u32 = 0x00db_a850;

    const DATA_OBJECT_GET_HANDLE: u32 = 0x00db_a810;

    const DATA_OBJECT_IS_NULL: u32 = 0x00db_a980;

    const DICT_CONSTRUCTOR: u32 = 0x00dc_8030;

    const DICT_DESTRUCTOR: u32 = 0x00dc_8080;

    const DICT_GET_CONTENTS: u32 = 0x00dc_72a0;

    const ISTREAM_CONSTRUCTOR: u32 = 0x00dc_c6a0;

    const ISTREAM_DESTRUCTOR: u32 = 0x00dc_c160;

    const KEY_CLASS_VERSION: u32 = 0x010c_fa58;

    const KEY_CONTENTS_VERSION: u32 = 0x010c_fa48;

    const MAP_GET_WITH_DEFAULT: u32 = 0x00cb_1cb0;

    const MEMORY_COMPARE: u32 = 0x00cb_1290;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const MEMORY_SET: u32 = 0x00cb_1280;

    const MEM_UTIL_COPY: u32 = 0x00d2_caa0;

    const MEM_UTIL_SET: u32 = 0x00d2_cab0;

    const MESSAGE_STREAM_NOT_OK: u32 = 0x010c_fab8;

    const MESSAGE_STREAM_NULL: u32 = 0x010c_facc;

    const MESSAGE_UNABLE_TO_DETECT: u32 = 0x010c_fa94;

    const MESSAGE_WRONG_PLATFORM: u32 = 0x010c_f9d8;

    const NATIVE_PACKFILE_LOAD: u32 = 0x00dc_0cd0;

    const PATCH_MANAGER_GET_UID: u32 = 0x00db_7dd0;

    const PLATFORM_LAYOUT_RULES: u32 = 0x011b_7b88;

    const RECOMPUTE_PATCH_DEPENDENCIES: u32 = 0x00db_8670;

    const REMOVE_REFERENCE: u32 = 0x00c9_05b0;

    const STRING_BUF_CONSTRUCTOR: u32 = 0x00d6_1a50;

    const STRING_CHR: u32 = 0x00cb_1140;

    const STRING_COMPARE: u32 = 0x00cb_0fa0;

    const STRING_LEN: u32 = 0x00cb_10d0;

    const STRING_MAP_CONSTRUCTOR: u32 = 0x00d8_7790;

    const STRING_MAP_DESTRUCTOR: u32 = 0x00d8_77d0;

    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;

    const STRING_PTR_CONSTRUCTOR: u32 = 0x00cb_0a60;

    const STRING_PTR_DESTRUCTOR: u32 = 0x00cb_0c00;

    const STRING_PTR_PRINTF: u32 = 0x00cb_0c70;

    const STRING_PTR_SET: u32 = 0x00cb_0c50;

    const STRING_STR: u32 = 0x00cb_1130;

    const STRING_TO_INT: u32 = 0x00cb_10f0;

    const TAGFILE_READER_CONSTRUCTOR: u32 = 0x00dc_5d30;

    const TAGFILE_READER_DETECT_FORMAT: u32 = 0x00dc_ca60;

    const TAGFILE_READER_LOAD: u32 = 0x00dc_5d50;

    const TAG_PACKFILE_OPEN: u32 = 0x010c_fa68;

    const TAG_PACKFILE_OPEN_CLOSE: u32 = 0x010c_fa74;

    const TAG_PACKFILE_OPEN_SPACE: u32 = 0x010c_fa84;

    const TO_OBJECT_WITH_REGISTRY: u32 = 0x00dc_32c0;

    const TO_RESOURCE_WITH_REGISTRY: u32 = 0x00dc_3300;

    const TYPE_INFO_REGISTRY_MERGE: u32 = 0x00d4_7970;

    const VERSION_3_0_0: u32 = 0x010c_fa28;

    const VERSION_3_1_0: u32 = 0x010c_fa3c;

    const VERSION_ERROR: u32 = 0x010c_fa34;

    const WORLD_CONSTRUCTOR: u32 = 0x00db_b360;

    const WORLD_DESTRUCTOR: u32 = 0x00db_b3f0;

    const WORLD_GET_CONTENTS: u32 = 0x00db_b620;

    const WORLD_SET_CLASS_REGISTRY: u32 = 0x00db_b490;

    const WORLD_SET_CONTENTS: u32 = 0x00db_b730;

    const WORLD_WRAP_OBJECT: u32 = 0x00db_b4f0;

    const EXTERNAL: &[u32] = &[
        MEMORY_ROUTER,
        STRING_PTR_CONSTRUCTOR,
        STRING_PTR_DESTRUCTOR,
        STRING_PTR_ASSIGN,
        STRING_PTR_SET,
        STRING_PTR_PRINTF,
        STRING_STR,
        STRING_LEN,
        STRING_CHR,
        STRING_COMPARE,
        MEMORY_COMPARE,
        MEMORY_SET,
        STRING_TO_INT,
        MEM_UTIL_SET,
        MEM_UTIL_COPY,
        CRT_MEMSET,
        STRING_BUF_CONSTRUCTOR,
        ARRAY_RESERVE,
        REMOVE_REFERENCE,
        STRING_MAP_CONSTRUCTOR,
        STRING_MAP_DESTRUCTOR,
        TYPE_INFO_REGISTRY_MERGE,
        CURRENT_VERSION,
        NATIVE_PACKFILE_LOAD,
        TAGFILE_READER_CONSTRUCTOR,
        TAGFILE_READER_LOAD,
        TAGFILE_READER_DETECT_FORMAT,
        WORLD_CONSTRUCTOR,
        WORLD_DESTRUCTOR,
        WORLD_SET_CONTENTS,
        WORLD_GET_CONTENTS,
        WORLD_SET_CLASS_REGISTRY,
        WORLD_WRAP_OBJECT,
        DICT_CONSTRUCTOR,
        DICT_DESTRUCTOR,
        DICT_GET_CONTENTS,
        DATA_OBJECT_CONSTRUCTOR,
        DATA_OBJECT_COPY_CONSTRUCTOR,
        DATA_OBJECT_DESTRUCTOR,
        DATA_OBJECT_IS_NULL,
        DATA_OBJECT_GET_CLASS,
        DATA_OBJECT_GET_HANDLE,
        DATA_CLASS_DESTRUCTOR,
        DATA_CLASS_GET_NAME,
        TO_OBJECT_WITH_REGISTRY,
        TO_RESOURCE_WITH_REGISTRY,
        CLASS_GET_DESCRIBED_VERSION,
        RECOMPUTE_PATCH_DEPENDENCIES,
        PATCH_MANAGER_GET_UID,
        APPLY_PATCHES,
        MAP_GET_WITH_DEFAULT,
        ISTREAM_CONSTRUCTOR,
        ISTREAM_DESTRUCTOR,
    ];

    const STRINGS: &[(u32, &str)] = &[
        (VERSION_3_0_0, "Havok-3.0.0"),
        (VERSION_3_1_0, "Havok-3.1.0"),
        (VERSION_ERROR, "error"),
        (KEY_CLASS_VERSION, "classversion"),
        (KEY_CONTENTS_VERSION, "contentsversion"),
        (TAG_PACKFILE_OPEN, "<hkpackfile"),
        (TAG_PACKFILE_OPEN_SPACE, "<hkpackfile "),
        (TAG_PACKFILE_OPEN_CLOSE, "<hkpackfile>"),
        (CURRENT_CONTENTS_VERSION, "Havok-7.1.0-r1"),
        (
            MESSAGE_UNABLE_TO_DETECT,
            "Unable to detect format from stream",
        ),
        (MESSAGE_STREAM_NOT_OK, "Stream is not ok"),
        (MESSAGE_STREAM_NULL, "Stream pointer is null"),
        (MESSAGE_WRONG_PLATFORM, "Wrong platform for packfile"),
    ];

    fn clear_word(e: &mut Engine, a: &[u32]) -> Ret {
        e.mem.set_u32(a[0], 0);
        answer(a[0])
    }

    fn mem_cmp(e: &mut Engine, a: &[u32]) -> Ret {
        let (x, y) = (e.mem.bytes(a[0], a[2]), e.mem.bytes(a[1], a[2]));
        answer(u32::from(x != y))
    }

    fn mem_copy(e: &mut Engine, a: &[u32]) -> Ret {
        let bytes = e.mem.bytes(a[1], a[2]);
        e.mem.write(a[0], &bytes);
        answer(a[0])
    }

    fn mem_set(e: &mut Engine, a: &[u32]) -> Ret {
        e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
        answer(a[0])
    }

    fn store_first_word(e: &mut Engine, a: &[u32]) -> Ret {
        e.mem.set_u32(a[0], a[1]);
        answer(a[0])
    }

    fn str_chr(e: &mut Engine, a: &[u32]) -> Ret {
        let text = e.mem.cstr(a[0]);
        let at = text.iter().position(|c| u32::from(*c) == a[1]);
        answer(at.map_or(0, |i| a[0] + i as u32))
    }

    fn str_cmp(e: &mut Engine, a: &[u32]) -> Ret {
        answer(u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])))
    }

    fn str_len(e: &mut Engine, a: &[u32]) -> Ret {
        answer(e.mem.cstr(a[0]).len() as u32)
    }

    fn str_str(e: &mut Engine, a: &[u32]) -> Ret {
        let haystack = e.mem.cstr(a[0]);
        let needle = e.mem.cstr(a[1]);
        let at = haystack
            .windows(needle.len())
            .position(|window| window == needle.as_slice());
        answer(at.map_or(0, |i| a[0] + i as u32))
    }

    fn string_ptr_assign(e: &mut Engine, a: &[u32]) -> Ret {
        if a[1] == 0 {
            e.mem.set_u32(a[0], 0);
        } else {
            let text = e.mem.cstr(a[1]);
            let copy = e.mem.alloc(text.len() as u32 + 1);
            e.mem.set_cstr(copy, &text);
            e.mem.set_u32(a[0], copy | 1);
        }
        Ret::default()
    }

    fn string_ptr_set(e: &mut Engine, a: &[u32]) -> Ret {
        let text = e.mem.bytes(a[1], a[2]);
        let copy = e.mem.alloc(a[2] + 1);
        e.mem.set_cstr(copy, &text);
        e.mem.set_u32(a[0], copy | 1);
        Ret::default()
    }

    fn text(e: &mut Engine, s: &str) -> u32 {
        let at = e.mem.alloc(s.len() as u32 + 1);
        e.mem.set_cstr(at, s.as_bytes());
        at
    }

    fn to_int(e: &mut Engine, a: &[u32]) -> Ret {
        let text = String::from_utf8(e.mem.cstr(a[0])).unwrap();
        answer(text.trim().parse::<i32>().map_or(a[1], |n| n as u32))
    }

    fn zero(_: &mut Engine, _: &[u32]) -> Ret {
        Ret::default()
    }

    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    fn stream(e: &mut Engine, data: &[u8], ok: bool, seekable: bool) -> u32 {
        let state = Rc::new(RefCell::new(StreamState {
            data: data.to_vec(),
            position: 0,
            ok,
            seekable,
        }));
        let slots: [u32; 7] = [0xc, 0x10, 0x1c, 0x20, 0x24, 0x28, 0x2c];
        let table: Vec<(u32, u32)> = slots.iter().map(|s| (*s, STREAM_SLOTS + s)).collect();
        let object = object_with_slots(e, &table);
        let s = Rc::clone(&state);
        e.register_double(STREAM_SLOTS + 0xc, move |e, a| {
            e.mem.set_u8(a[1], u8::from(s.borrow().ok));
            answer(a[1])
        });
        let s = Rc::clone(&state);
        e.register_double(STREAM_SLOTS + 0x10, move |e, a| {
            let mut st = s.borrow_mut();
            let count = (a[2] as usize).min(st.data.len() - st.position);
            let chunk = st.data[st.position..st.position + count].to_vec();
            e.mem.write(a[1], &chunk);
            st.position += count;
            answer(count as u32)
        });
        e.register(STREAM_SLOTS + 0x1c, zero);
        let s = Rc::clone(&state);
        e.register_double(STREAM_SLOTS + 0x20, move |_, _| {
            s.borrow_mut().position = 0;
            Ret::default()
        });
        let s = Rc::clone(&state);
        e.register_double(STREAM_SLOTS + 0x24, move |e, a| {
            e.mem.set_u8(a[1], u8::from(s.borrow().seekable));
            answer(a[1])
        });
        let s = Rc::clone(&state);
        e.register_double(STREAM_SLOTS + 0x28, move |_, a| {
            let mut st = s.borrow_mut();
            st.position = if a[2] == 2 {
                st.data.len()
            } else {
                a[1] as usize
            };
            Ret::default()
        });
        let s = Rc::clone(&state);
        e.register_double(STREAM_SLOTS + 0x2c, move |_, _| {
            answer(s.borrow().position as u32)
        });
        object
    }

    const STREAM_SLOTS: u32 = 0x0a00_0000;

    struct StreamState {
        data: Vec<u8>,
        position: usize,
        ok: bool,
        seekable: bool,
    }

    fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for (slot, target) in slots {
            e.mem.set_u32(vtable + slot, *target);
        }
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, vtable);
        object
    }

    const TAGFILE_WRITER_SAVE_SLOT: u32 = TAGFILE_WRITER_VTABLE + 0xc;

    const TAGFILE_WRITER_VTABLE: u32 = 0x010c_f9c8;

    const SAVE_DOUBLE: u32 = 0x0a50_0000;

    const DEPRECATED_LOADER_SINGLETON: u32 = 0x0126_9b74;

    const PATCH_MANAGER_SINGLETON: u32 = 0x0126_9b70;

    const REGISTRIES_SINGLETON: u32 = 0x0126_8b08;

    fn header(e: &mut Engine, format: u32, version: Option<&str>, rules: [u8; 4]) -> u32 {
        let record = e.mem.alloc(0xc);
        e.mem.set_u32(record, format);
        if let Some(version) = version {
            let at = text(e, version);
            e.mem.set_u32(record + 4, at);
        }
        e.mem.write(record + 8, &rules);
        record
    }

    fn install_router(e: &mut Engine) -> Frees {
        let frees: Frees = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&frees);
        e.register_double(ALLOCATOR_FREE, move |_, a| {
            log.borrow_mut().push([a[1], a[2]]);
            Ret::default()
        });
        let allocator = object_with_slots(e, &[(0x10, ALLOCATOR_FREE)]);
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0xc, allocator);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| answer(router));
        frees
    }

    fn install_singletons(e: &mut Engine) -> u32 {
        let class_registry = object_with_slots(e, &[(0x10, CLASS_REGISTRY_LOOKUP)]);
        e.register_double(CLASS_REGISTRY_LOOKUP, |_, _| answer(0));
        e.register(REGISTRIES_SLOTS + 0xc, |_, _| answer(0x7001));
        e.register_double(REGISTRIES_SLOTS + 0x10, move |_, _| answer(class_registry));
        let registries = object_with_slots(
            e,
            &[
                (0xc, REGISTRIES_SLOTS + 0xc),
                (0x10, REGISTRIES_SLOTS + 0x10),
            ],
        );
        e.mem.set_u32(REGISTRIES_SINGLETON, registries);
        for slot in [0x10, 0x14, 0x18] {
            e.register_double(DEPRECATED_SLOTS + slot, move |_, _| answer(0xd000 + slot));
        }
        let deprecated = object_with_slots(
            e,
            &[
                (0x10, DEPRECATED_SLOTS + 0x10),
                (0x14, DEPRECATED_SLOTS + 0x14),
                (0x18, DEPRECATED_SLOTS + 0x18),
            ],
        );
        e.mem.set_u32(DEPRECATED_LOADER_SINGLETON, deprecated);
        e.mem.set_u32(PATCH_MANAGER_SINGLETON, 0x7002);
        class_registry
    }

    fn next_frame(e: &mut Engine, size: u32) -> u32 {
        e.next_stack_local(size)
    }

    const ALLOCATOR_FREE: u32 = 0x0a60_0010;

    const CLASS_REGISTRY_LOOKUP: u32 = 0x0a40_0010;

    const DEPRECATED_SLOTS: u32 = 0x0a30_0000;

    type Frees = Rc<RefCell<Vec<[u32; 2]>>>;

    const REGISTRIES_SLOTS: u32 = 0x0a20_0000;

    #[test]
    fn hk_serialize_util_save_tagfile() {
        Diff::new(entry!(0x00d4_85a0, hkserializeutil_service::hk_serialize_util_save_tagfile(u32, u32, u32, u32, u32) -> u32)).goes_by_address(&[0x00db_b730,0x00db_b620,0x00d4_8560,0x00db_a7f0,0x00db_b3f0, 0x00db_b360]).max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x010c_f000, 0x1000);
        e.map(0x011b_7000, 0x1000);
        e.map(0x0126_8000, 0x2000);
        for address in EXTERNAL {
            e.register(*address, zero);
        }
        e.register(STRING_STR, str_str);
        e.register(STRING_LEN, str_len);
        e.register(STRING_CHR, str_chr);
        e.register(STRING_COMPARE, str_cmp);
        e.register(MEMORY_COMPARE, mem_cmp);
        e.register(MEMORY_SET, mem_set);
        e.register(MEM_UTIL_SET, mem_set);
        e.register(CRT_MEMSET, mem_set);
        e.register(MEM_UTIL_COPY, mem_copy);
        e.register(STRING_TO_INT, to_int);
        e.register(STRING_PTR_CONSTRUCTOR, clear_word);
        e.register(STRING_PTR_ASSIGN, string_ptr_assign);
        e.register(STRING_PTR_SET, string_ptr_set);
        e.register(STRING_BUF_CONSTRUCTOR, store_first_word);
        for (address, text) in STRINGS {
            e.mem.set_cstr(*address, text.as_bytes());
        }
        e.mem.write(PLATFORM_LAYOUT_RULES, &[1, 2, 3, 4]);

        e.mem.set_u32(TAGFILE_WRITER_SAVE_SLOT, SAVE_DOUBLE);
        let seen: Rc<RefCell<Vec<[u32; 6]>>> = Rc::new(RefCell::new(Vec::new()));
        let log = Rc::clone(&seen);
        e.register_double(SAVE_DOUBLE, move |e, a| {
            let listener = a[3];
            log.borrow_mut().push([
                a[1],
                a[2],
                e.mem.u32(listener),
                e.mem.u32(listener + 8),
                e.mem.u32(listener + 0xc),
                u32::from(e.mem.u16(listener + 6)),
            ]);
            answer(0x5a5a)
        });
        e.register(WORLD_GET_CONTENTS, |e, a| {
            e.mem.set_u32(a[1], 0xc0de);
            answer(a[1])
        });

args![0x1111u32, 0x2222u32, 0x3333u32, 0x4444u32, 0x5555u32+case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn load_packfile() {
        Diff::new(
            entry!(0x00d4_8760, hkserializeutil_service::load_packfile(u32, u32, u32, u32) -> u32),
        )
        .goes_by_address(&[0x00dc_0fb0, 0x00d4_9350, 0x00d4_8680, 0x00c8_5750])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x010c_f000, 0x1000);
            e.map(0x011b_7000, 0x1000);
            e.map(0x0126_8000, 0x2000);
            for address in EXTERNAL {
                e.register(*address, zero);
            }
            e.register(STRING_STR, str_str);
            e.register(STRING_LEN, str_len);
            e.register(STRING_CHR, str_chr);
            e.register(STRING_COMPARE, str_cmp);
            e.register(MEMORY_COMPARE, mem_cmp);
            e.register(MEMORY_SET, mem_set);
            e.register(MEM_UTIL_SET, mem_set);
            e.register(CRT_MEMSET, mem_set);
            e.register(MEM_UTIL_COPY, mem_copy);
            e.register(STRING_TO_INT, to_int);
            e.register(STRING_PTR_CONSTRUCTOR, clear_word);
            e.register(STRING_PTR_ASSIGN, string_ptr_assign);
            e.register(STRING_PTR_SET, string_ptr_set);
            e.register(STRING_BUF_CONSTRUCTOR, store_first_word);
            for (address, text) in STRINGS {
                e.mem.set_cstr(*address, text.as_bytes());
            }
            e.mem.write(PLATFORM_LAYOUT_RULES, &[1, 2, 3, 4]);

            install_singletons(e);
            let _frees = install_router(e);
            e.register_double(ARRAY_RESERVE, |e, a| {
                let data = e.mem.alloc(a[2]);
                e.mem.set_u32(a[1], data);
                e.mem.set_u32(a[1] + 8, a[2]);
                Ret::default()
            });
            let current = text(e, "Havok-7.1.0-r1");
            e.register_double(CURRENT_VERSION, move |_, _| answer(current));
            e.register(NATIVE_PACKFILE_LOAD, |_, a| answer(a[0] ^ a[1] ^ a[2]));
            let record = header(e, 2, Some("Havok-7.1.0-r1"), [1, 2, 3, 4]);
            let source = stream(e, &[9; 64], true, true);

            let frame = next_frame(e, 0x18);
            let _flag_frame = e.with_stack(0x18, |e, outer| {
                assert_eq!(outer.addr(), frame);
                e.next_stack_local(8)
            });
            args![0xe000u32, record, source, 0x7001u32 + case.word(0)].to_vec()
        })
        .goes_by_address(&[0x00dc_0cd0])
        .run()
        .assert_same();
    }
}
mod hkserverprocesshandler_service {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::serialization_and_statistics::hkserverprocesshandler_service;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const FREE: u32 = 0x0040_1030;

    const IARCHIVE_IS_OK: u32 = 0x00dd_90e0;

    const IARCHIVE_READ_ARRAY_GENERIC: u32 = 0x00dd_8fe0;

    const INPUT_OBJECT_CONSTRUCTOR: u32 = 0x00dd_abe0;

    const MAP_CLEANUP: u32 = 0x00a2_9680;

    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;

    const MAP_RESERVE: u32 = 0x00cb_1fe0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const OARCHIVE_IS_OK: u32 = 0x00d6_07e0;

    const OARCHIVE_WRITE_16: u32 = 0x00d6_0920;

    const OARCHIVE_WRITE_32: u32 = 0x00d6_0940;

    const OARCHIVE_WRITE_BYTE: u32 = 0x00d6_05d0;

    const OARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;

    const OUTPUT_OBJECT_CONSTRUCTOR: u32 = 0x00dd_a6e0;

    const REGISTRY_MAKE_PROCESS: u32 = 0x00dd_92f0;

    const ROUTER_CONSUME_COMMANDS: u32 = 0x00dd_9660;

    const ROUTER_OBJECT_CONSTRUCTOR: u32 = 0x00dd_9cc0;

    const ROUTER_REGISTER: u32 = 0x00dd_9600;

    const ROUTER_UNREGISTER: u32 = 0x00dd_95b0;

    const STRING_LEN: u32 = 0x00cb_10d0;

    const EXTERNAL: &[u32] = &[
        MEMORY_ROUTER,
        OARCHIVE_WRITE_32,
        OARCHIVE_WRITE_16,
        OARCHIVE_WRITE_RAW,
        OARCHIVE_WRITE_BYTE,
        OARCHIVE_IS_OK,
        IARCHIVE_READ_ARRAY_GENERIC,
        IARCHIVE_IS_OK,
        STRING_LEN,
        FREE,
        MAP_CLEAR_AND_DEALLOCATE,
        MAP_CLEANUP,
        MAP_RESERVE,
        ROUTER_REGISTER,
        ROUTER_UNREGISTER,
        ROUTER_CONSUME_COMMANDS,
        REGISTRY_MAKE_PROCESS,
        ARRAY_RESERVE_MORE,
        INPUT_OBJECT_CONSTRUCTOR,
        OUTPUT_OBJECT_CONSTRUCTOR,
        ROUTER_OBJECT_CONSTRUCTOR,
    ];

    type Log = Rc<RefCell<Vec<(u32, Vec<u32>)>>>;

    fn handler_with_processes(e: &mut Engine, ids: &[u32], log: &Log) -> u32 {
        let this = e.mem.alloc(0x60);
        let data = e.mem.alloc(4 * ids.len().max(1) as u32);
        for (i, id) in ids.iter().enumerate() {
            let p = process(e, *id, log);
            e.mem.set_u32(data + 4 * i as u32, p);
        }
        e.mem.set_u32(this + 0x38, data);
        e.mem.set_u32(this + 0x3c, ids.len() as u32);
        e.mem.set_u32(this + 0x40, 8);
        this
    }

    fn process(e: &mut Engine, id: u32, log: &Log) -> u32 {
        let base = 0x0b20_0000 + 0x100 * id;
        e.register_double(base + 4, move |_, _| answer(id));
        let l = Rc::clone(log);
        e.register_double(base + 0x18, move |_, a| {
            l.borrow_mut().push((id, a[1..].to_vec()));
            Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(base, move |_, a| {
            l.borrow_mut().push((0x1000 + id, a[1..].to_vec()));
            Ret::default()
        });
        let l = Rc::clone(log);
        e.register_double(base + 0x14, move |_, _| {
            l.borrow_mut().push((0x2000 + id, vec![]));
            Ret::default()
        });
        object_with_slots(
            e,
            &[
                (0, base),
                (4, base + 4),
                (0x14, base + 0x14),
                (0x18, base + 0x18),
            ],
        )
    }

    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    fn object_with_slots(e: &mut Engine, slots: &[(u32, u32)]) -> u32 {
        let vtable = e.mem.alloc(0x40);
        for (slot, target) in slots {
            e.mem.set_u32(vtable + slot, *target);
        }
        let object = e.mem.alloc(0x20);
        e.mem.set_u32(object, vtable);
        object
    }

    const PROCESS_REGISTRY: u32 = 0x0126_9cd0;

    fn install_allocator(e: &mut Engine) -> (u32, Log) {
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let l = Rc::clone(&log);
        e.register_double(0x0b00_0004, move |e, a| {
            l.borrow_mut().push((4, a[1..].to_vec()));
            answer(e.mem.alloc(a[1]))
        });
        let l = Rc::clone(&log);
        e.register_double(0x0b00_0008, move |_, a| {
            l.borrow_mut().push((8, a[1..].to_vec()));
            Ret::default()
        });
        let l = Rc::clone(&log);
        e.register_double(0x0b00_000c, move |e, a| {
            l.borrow_mut().push((0xc, vec![e.mem.u32(a[1])]));
            let size = e.mem.u32(a[1]);
            e.mem.set_u32(a[1], size * 2);
            answer(e.mem.alloc(size * 2))
        });
        let l = Rc::clone(&log);
        e.register_double(0x0b00_0010, move |_, a| {
            l.borrow_mut().push((0x10, a[1..].to_vec()));
            Ret::default()
        });
        let allocator = object_with_slots(
            e,
            &[
                (4, 0x0b00_0004),
                (8, 0x0b00_0008),
                (0xc, 0x0b00_000c),
                (0x10, 0x0b00_0010),
            ],
        );
        let router = e.mem.alloc(0x20);
        e.mem.set_u32(router + 0x10, allocator);
        e.register_double(MEMORY_ROUTER, move |_, _| answer(router));
        (allocator, log)
    }

    #[test]
    fn removes_the_process_by_swapping_in_the_last() {
        Diff::new(entry!(0x00d6_0e20, hkserverprocesshandler_service::removes_the_process_by_swapping_in_the_last(u32, u32) -> u32)).goes_by_address(&[0x00d6_0d40,0x00dd_95b0]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0126_9000, 0x1000);
        for address in EXTERNAL {
            e.register(*address, |_, _| Ret::default());
        }

        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let whole = handler_with_processes(e, &[1, 2, 3], &log);
        let this = whole + 8;
        let data = e.mem.u32(whole + 0x38);
        let _first = e.mem.u32(data);
        let _last = e.mem.u32(data + 8);
        let _second = e.mem.u32(data + 4);

args![this, case.word(0)].to_vec()
}).run().assert_same();
    }

    #[test]
    fn adds_a_new_process_and_registers_it() {
        Diff::new(entry!(0x00d6_0e80, hkserverprocesshandler_service::adds_a_new_process_and_registers_it(u32, u32) -> u32)).goes_by_address(&[0x00d6_0d40,0x00c8_5750]).allow_nan_payloads().max_calls(2000).inputs(&[engine_core::typed::diff::Input::Flag]).setup(|e,case|{


        e.map(0x0126_9000, 0x1000);
        for address in EXTERNAL {
            e.register(*address, |_, _| Ret::default());
        }

        install_allocator(e);
        let log: Log = Rc::new(RefCell::new(Vec::new()));
        let whole = handler_with_processes(e, &[1], &log);
        let this = whole + 8;

        e.mem.set_u32(this + 0xc, 0xaaa1);
        e.mem.set_u32(this + 0x10, 0xbbb2);
        e.mem.set_u32(this + 0x14, 0xccc3);
        let created = process(e, 5, &log);
        e.register_double(REGISTRY_MAKE_PROCESS, move |_, _| answer(created));
        let registry = e.mem.alloc(0x20);
        e.mem.set_u32(PROCESS_REGISTRY, registry);

args![this, 1u32+case.word(0)].to_vec()
}).goes_by_address(&[0x00dd_92f0, 0x00dd_9600]).run().assert_same();
    }
}
mod hkstatisticsprocess_sweep {

    use engine_core::prelude::*;
    use engine_core::typed::diff::Diff;
    use engine_typed::havok::serialization_and_statistics::hkstatisticsprocess_sweep;
    use std::cell::RefCell;
    use std::rc::Rc;
    const ARRAY_RESERVE: u32 = 0x00c9_08c0;

    const ARRAY_RESERVE_MORE: u32 = 0x00c9_0940;

    const ARRAY_STREAM_WRITER_CONSTRUCTOR: u32 = 0x00cc_06f0;

    const ARRAY_STREAM_WRITER_DESTRUCTOR: u32 = 0x00cc_0780;

    const FRAME_INFO_CONSTRUCTOR: u32 = 0x00e0_c320;

    const GET_TICKS_PER_SECOND: u32 = 0x00d6_0580;

    const LAYOUT_RULES_COPY: u32 = 0x00dc_1680;

    const MAP_CLEANUP: u32 = 0x00a2_9680;

    const MAP_CLEAR_AND_DEALLOCATE: u32 = 0x00cb_1a90;

    const MAP_RESERVE: u32 = 0x00cb_1fe0;

    const MEMORY_ROUTER: u32 = 0x00c8_5750;

    const OARCHIVE_WRITE_32: u32 = 0x00d6_0940;

    const OARCHIVE_WRITE_32U: u32 = 0x00d6_0960;

    const OARCHIVE_WRITE_BYTE: u32 = 0x00d6_05d0;

    const OARCHIVE_WRITE_RAW: u32 = 0x00d6_07b0;

    const PROCESS_FACTORY_REGISTER: u32 = 0x00dd_9380;

    const READ_MONITOR_RANGE: u32 = 0x00e0_cd20;

    const STRING_MAP_ARRAY_CONSTRUCTOR: u32 = 0x00e0_f6e0;

    const STRING_MAP_ELEMENT_CONSTRUCTOR: u32 = 0x00e0_bf20;

    const STRING_PTR_ASSIGN: u32 = 0x00cb_0c10;

    const STRING_PTR_DESTRUCTOR: u32 = 0x00cb_0c00;

    const THOUSAND: u32 = 0x0101_7b70;

    const TLS_GET_VALUE: u32 = 0x00fd_f044;

    const WRITE_OBJECT: u32 = 0x00e0_bd40;

    const ALLOCATE_SLOT: u32 = 0x0f00_000c;

    const FREE_SLOT: u32 = 0x0f00_0010;

    type Log = crate::Observations<(u32, Vec<u32>)>;

    fn answer(eax: u32) -> Ret {
        Ret {
            eax,
            ..Ret::default()
        }
    }

    fn logging(e: &mut Engine, log: &Log, address: u32, result: u32) {
        let l = Rc::clone(log);
        e.register_double(address, move |_, a| {
            l.borrow_mut().push((address, a.to_vec()));
            answer(result)
        });
    }

    #[test]
    fn hk_monitor_stream_string_map_destructor() {
        Diff::new(entry!(
            0x00dd_c870,
            hkstatisticsprocess_sweep::hk_monitor_stream_string_map_destructor(Ptr)
        ))
        .goes_by_address(&[0x00c8_5750, 0x00cb_0c00])
        .allow_nan_payloads()
        .max_calls(2000)
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, case| {
            e.map(0x0101_7000, 0x1000);
            e.map(0x0126_8000, 0x2000);
            e.mem.set_f64(THOUSAND, 1000.0);
            let log: Log = Rc::new(RefCell::new(Vec::new()));
            let l = Rc::clone(&log);
            e.register_double(ALLOCATE_SLOT, move |e, a| {
                let requested = e.mem.u32(a[1]);
                l.borrow_mut().push((ALLOCATE_SLOT, vec![requested]));
                e.mem.set_u32(a[1], requested + 4);
                answer(e.mem.alloc(requested + 4))
            });
            let l = Rc::clone(&log);
            e.register_double(FREE_SLOT, move |_, a| {
                l.borrow_mut().push((FREE_SLOT, a[1..].to_vec()));
                Ret::default()
            });
            let vtable = e.mem.alloc(0x40);
            e.mem.set_u32(vtable + 0xc, ALLOCATE_SLOT);
            e.mem.set_u32(vtable + 0x10, FREE_SLOT);
            let allocator = e.mem.alloc(0x10);
            e.mem.set_u32(allocator, vtable);
            let router = e.mem.alloc(0x20);
            e.mem.set_u32(router + 0x10, allocator);
            e.register_double(MEMORY_ROUTER, move |_, _| answer(router));

            let l = Rc::clone(&log);
            e.register_double(ARRAY_RESERVE_MORE, move |e, a| {
                l.borrow_mut().push((ARRAY_RESERVE_MORE, a.to_vec()));
                let (array, element_size) = (a[1], a[2]);
                let size = e.mem.u32(array + 4);
                let capacity = (size * 2).max(1);
                let data = e.mem.alloc(capacity * element_size);
                if size > 0 {
                    let old = e.mem.u32(array);
                    let kept = e.mem.bytes(old, size * element_size);
                    e.mem.write(data, &kept);
                }
                e.mem.set_u32(array, data);
                e.mem.set_u32(array + 8, capacity);
                Ret::default()
            });
            let l = Rc::clone(&log);
            e.register_double(STRING_MAP_ARRAY_CONSTRUCTOR, move |e, a| {
                l.borrow_mut()
                    .push((STRING_MAP_ARRAY_CONSTRUCTOR, a.to_vec()));
                e.mem.set_u32(a[0], 0);
                e.mem.set_u32(a[0] + 4, 0);
                e.mem.set_u32(a[0] + 8, 0x8000_0000);
                answer(a[0])
            });
            for address in [
                FRAME_INFO_CONSTRUCTOR,
                GET_TICKS_PER_SECOND,
                ARRAY_STREAM_WRITER_CONSTRUCTOR,
                ARRAY_STREAM_WRITER_DESTRUCTOR,
                LAYOUT_RULES_COPY,
                WRITE_OBJECT,
                ARRAY_RESERVE,
                MAP_RESERVE,
                MAP_CLEAR_AND_DEALLOCATE,
                MAP_CLEANUP,
                STRING_MAP_ELEMENT_CONSTRUCTOR,
                READ_MONITOR_RANGE,
                STRING_PTR_ASSIGN,
                STRING_PTR_DESTRUCTOR,
                OARCHIVE_WRITE_32U,
                OARCHIVE_WRITE_32,
                OARCHIVE_WRITE_RAW,
                OARCHIVE_WRITE_BYTE,
                PROCESS_FACTORY_REGISTER,
                TLS_GET_VALUE,
            ] {
                logging(e, &log, address, 0);
            }

            let map = e.mem.alloc(12);
            let data = e.mem.alloc(0x40);
            e.mem.set_u32(map, data);
            e.mem.set_u32(map + 4, 3);
            e.mem.set_u32(map + 8, 4 + case.word(0));
            args![Ptr::<()>::new(map)].to_vec()
        })
        .run()
        .assert_same();
    }
}
