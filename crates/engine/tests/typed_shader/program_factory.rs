//! Differential tests for `engine_typed::shader::program_factory` (`gamebryo-054`, 43 functions).
//!
//! Every reached native family (`shader`, `crt`, `dispatch`, `draw`, `draw_f`, `game_update`,
//! `scene_node`, `LEAVES`) is enabled so `typed_call!` paths execute real native callees end-to-end.

use super::{gamebryo_heap, ret, set, vtable};
use engine_core::prelude::*;
use engine_core::typed::diff::{Case, Diff, Input};
use engine_typed::shader::program_factory as pf;
use engine_typed::{crt, dispatch, draw, draw_f, game_update, scene_node, shader};

const FACTORY_INSTANCE: u32 = 0x0126_fa10;
const CREATOR_MAP_SLOT: u32 = 0x0126_fa14;
const FACTORY_DEVICE: u32 = 0x0126_fa18;

const OBJECT_COUNT: u32 = 0x011f_4400;
const NODE_POOL_FREE_LIST: u32 = 0x011c_5f58;
const NODE_POOL_LOCK: u32 = 0x011c_5f80;
const NODE_POOL_LOCK_COUNT: u32 = 0x011c_5f84;
const FILE_ACCESS_CELL: u32 = 0x011a_c228;
const EMPTY_STRING: u32 = 0x0101_1584;

const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;
const IMPORT_INTERLOCKED_COMPARE_EXCHANGE: u32 = 0x00fd_f1bc;
const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const IMPORT_GET_CURRENT_THREAD_ID: u32 = 0x00fd_f1d0;
const NI_SPRINTF: u32 = 0x00a3_05b0;
const MAP_GET_AT: u32 = 0x00a5_3c30;
const REPORT_ERROR: u32 = 0x00aa_0020;
const MAP_GET_NEXT: u32 = 0x00b5_7f20;
const SPLIT_PATH: u32 = 0x00e9_83f0;
const GET_FILE_EXTENSION: u32 = 0x00e9_8430;
const POOL_REFILL: u32 = 0x0043_a080;

/// Synthetic test callback addresses past `.text`.
const FILE_ACCESS_FN: u32 = 0x00ff_9000;
const MAP_VT_DELETE: u32 = 0x00ff_9010;
const MAP_VT_HASH: u32 = 0x00ff_9014;
const MAP_VT_EQUAL: u32 = 0x00ff_9018;
const MAP_VT_SET_VALUE: u32 = 0x00ff_901c;
const MAP_VT_CLEAR_VALUE: u32 = 0x00ff_9020;
const MAP_VT_NEW_ITEM: u32 = 0x00ff_9024;
const MAP_VT_DELETE_ITEM: u32 = 0x00ff_9028;

const LOG_PAGE: u32 = 0x0380_0000;
const LOG_CURSOR: u32 = 0x0380_0000;
const LOG_ENTRIES: u32 = 0x0380_0010;

/// Appends a marker word into `LOG_PAGE` so memory comparison catches changed call order/args.
pub(crate) fn log_word(e: &mut Engine, word: u32) {
    let n = e.mem.u32(LOG_CURSOR);
    set(e, LOG_ENTRIES + n * 4, word);
    set(e, LOG_CURSOR, n + 1);
}

pub(crate) fn alloc_cstr(e: &mut Engine, bytes: &[u8]) -> u32 {
    let p = e.mem.alloc((bytes.len() + 1).max(4) as u32);
    e.mem.set_cstr(p, bytes);
    p
}

trait FactoryDiff {
    fn factory_families(self) -> Diff;
}

impl FactoryDiff for Diff {
    fn factory_families(self) -> Diff {
        self.family(&shader::SHADER)
            .family(&crt::CRT)
            .family(&dispatch::DISPATCH)
            .family(&draw::DRAW)
            .family(&draw_f::DRAW_F)
            .family(&game_update::GAME_UPDATE)
            .family(&scene_node::SCENE_NODE)
            .family(&engine_core::typed::leaf::LEAVES)
            .max_calls(4_000)
            .stack_bytes(0x600)
    }
}

/// Sets up shared guest memory, real allocator/pool backing, real map vtables and stand-ins for
/// non-native/overridable callees.
pub(crate) fn setup_world(e: &mut Engine) {
    e.map(0x0126_f000, 0x1000);
    e.map(0x0127_0000, 0x1000);
    e.map(0x011c_5000, 0x1000);
    e.map(0x011f_4000, 0x1000);
    e.map(0x011a_c000, 0x1000);
    e.map(0x0101_1000, 0x1000);
    e.map(0x0104_f000, 0x1000);
    e.map(0x010f_0000, 0x2000);
    e.map(LOG_PAGE, 0x2000);
    e.mem.set_u8(EMPTY_STRING, 0);
    e.mem.set_cstr(0x0104_f208, b"%s%s%s");
    e.mem.set_cstr(0x010f_0dc0, b"%s\\%s%s");
    set(e, OBJECT_COUNT, 10);
    set(e, NODE_POOL_LOCK, 0);
    set(e, NODE_POOL_LOCK_COUNT, 0);
    let mut free = 0u32;
    for _ in 0..8 {
        let node = e.mem.alloc(0xc);
        set(e, node, free);
        free = node;
    }
    set(e, NODE_POOL_FREE_LIST, free);
    e.register(POOL_REFILL, |e, _| {
        let node = e.mem.alloc(0xc);
        set(e, node, e.mem.u32(NODE_POOL_FREE_LIST));
        set(e, NODE_POOL_FREE_LIST, node);
        Ret::default()
    });
    gamebryo_heap(
        e,
        |e, a| {
            let size = e.mem.u32(a[1]);
            ret(e.mem.alloc(size.max(4)))
        },
        |e, a| {
            log_word(e, 0xF000_0000 | (a[2] & 0xff));
            log_word(e, a[1]);
            Ret::default()
        },
    );
    e.register(MEMORY_MANAGER_ALLOCATE, |e, a| {
        ret(e.mem.alloc(a[1].max(4)))
    });
    e.register(MEMORY_MANAGER_FREE, |e, a| {
        log_word(e, 0xF100_0000);
        log_word(e, a[1]);
        Ret::default()
    });
    e.register(IMPORT_INTERLOCKED_INCREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_add(1);
        set(e, a[0], v);
        ret(v)
    });
    e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_sub(1);
        set(e, a[0], v);
        ret(v)
    });
    e.register(IMPORT_INTERLOCKED_COMPARE_EXCHANGE, |e, a| {
        let old = e.mem.u32(a[0]);
        if old == a[2] {
            set(e, a[0], a[1]);
        }
        ret(old)
    });
    e.register(IMPORT_GET_CURRENT_THREAD_ID, |_, _| ret(1));
    e.register(REPORT_ERROR, |e, a| {
        log_word(e, 0xE000_0000 | a[1]);
        log_word(e, a[2]);
        Ret::default()
    });
    set(e, FILE_ACCESS_CELL, FILE_ACCESS_FN);
    e.register(FILE_ACCESS_FN, |_, _| ret(0));

    e.register(MAP_VT_DELETE, |e, a| {
        log_word(e, 0xD000_0000 | a[1]);
        log_word(e, a[0]);
        Ret::default()
    });
    e.register(MAP_VT_HASH, |e, a| {
        let map = a[0];
        let key = a[1];
        let buckets = e.mem.u32(map + 4).max(1);
        let first = if key != 0 {
            u32::from(e.mem.u8(key))
        } else {
            0
        };
        ret(first % buckets)
    });
    e.register(MAP_VT_EQUAL, |e, a| {
        let left = e.mem.cstr(a[1]);
        let right = e.mem.cstr(a[2]);
        ret(u32::from(left == right))
    });
    e.register(MAP_VT_SET_VALUE, |e, a| {
        set(e, a[1] + 4, a[2]);
        set(e, a[1] + 8, a[3]);
        Ret::default()
    });
    e.register(MAP_VT_CLEAR_VALUE, |e, a| {
        log_word(e, 0xC000_0000);
        log_word(e, e.mem.u32(a[1] + 4));
        Ret::default()
    });
    e.register(MAP_VT_NEW_ITEM, |e, _| ret(e.mem.alloc(0xc)));
    e.register(MAP_VT_DELETE_ITEM, |e, a| {
        log_word(e, 0xC100_0000);
        log_word(e, a[1]);
        Ret::default()
    });

    let map_slots = [
        MAP_VT_DELETE,
        MAP_VT_HASH,
        MAP_VT_EQUAL,
        MAP_VT_SET_VALUE,
        MAP_VT_CLEAR_VALUE,
        MAP_VT_NEW_ITEM,
        MAP_VT_DELETE_ITEM,
    ];
    for vt in [
        0x010f_0df0u32,
        0x010f_0e10,
        0x010f_0e30,
        0x010f_0e50,
        0x010f_0e70,
        0x010f_0e90,
        0x010f_0eb0,
        0x010f_0ed0,
        0x010f_0ef0,
        0x010f_0f10,
        0x010f_0f30,
        0x010f_0f50,
    ] {
        e.put_vtable(vt, &map_slots);
    }

    e.register(MAP_GET_AT, |e, a| {
        let map = a[0];
        let key = a[1];
        let out = a[2];
        let size = e.mem.u32(map + 4);
        let buckets = e.mem.u32(map + 8);
        if size == 0 || buckets == 0 || key == 0 {
            return ret(0);
        }
        let target = e.mem.cstr(key);
        for i in 0..size {
            let mut item = e.mem.u32(buckets + i * 4);
            while item != 0 {
                let item_key = e.mem.u32(item + 4);
                if item_key != 0 && e.mem.cstr(item_key) == target {
                    set(e, out, e.mem.u32(item + 8));
                    return ret(1);
                }
                item = e.mem.u32(item);
            }
        }
        ret(0)
    });

    e.register(MAP_GET_NEXT, |e, a| {
        let map = a[0];
        let pos_ptr = a[1];
        let key_out = a[2];
        let val_out = a[3];
        let cur = e.mem.u32(pos_ptr);
        if cur == 0 {
            return Ret::default();
        }
        set(e, key_out, e.mem.u32(cur + 4));
        set(e, val_out, e.mem.u32(cur + 8));
        let mut next = e.mem.u32(cur);
        if next == 0 {
            let size = e.mem.u32(map + 4);
            let buckets = e.mem.u32(map + 8);
            let mut found_bucket = None;
            for i in 0..size {
                let mut p = e.mem.u32(buckets + i * 4);
                while p != 0 {
                    if p == cur {
                        found_bucket = Some(i);
                        break;
                    }
                    p = e.mem.u32(p);
                }
                if found_bucket.is_some() {
                    break;
                }
            }
            if let Some(b) = found_bucket {
                for j in (b + 1)..size {
                    let head = e.mem.u32(buckets + j * 4);
                    if head != 0 {
                        next = head;
                        break;
                    }
                }
            }
        }
        set(e, pos_ptr, next);
        Ret::default()
    });

    e.register(SPLIT_PATH, |e, a| {
        let src = e.mem.cstr(a[0]);
        let (name_part, ext_part) = match src.iter().rposition(|&b| b == b'.') {
            Some(dot) => (&src[..dot], &src[dot..]),
            None => (src.as_slice(), &b""[..]),
        };
        e.mem.set_cstr(a[1], b"");
        e.mem.set_cstr(a[2], b"");
        e.mem.set_cstr(a[3], name_part);
        e.mem.set_cstr(a[4], ext_part);
        Ret::default()
    });

    e.register(NI_SPRINTF, |e, a| {
        let dst = a[0];
        let fmt = e.mem.cstr(a[2]);
        let dir = e.mem.cstr(a[3]);
        let name = e.mem.cstr(a[4]);
        let ext = e.mem.cstr(a[5]);
        let mut out = Vec::new();
        out.extend_from_slice(&dir);
        if fmt == b"%s\\%s%s" {
            out.push(b'\\');
        }
        out.extend_from_slice(&name);
        out.extend_from_slice(&ext);
        e.mem.set_cstr(dst, &out);
        ret(out.len() as u32)
    });

    e.register(GET_FILE_EXTENSION, |e, a| {
        let src = e.mem.cstr(a[0]);
        let ext = match src.iter().rposition(|&b| b == b'.') {
            Some(dot) => &src[dot..],
            None => &b""[..],
        };
        e.mem.set_cstr(a[1], ext);
        Ret::default()
    });
}

fn make_string_map(
    e: &mut Engine,
    vtable_addr: u32,
    buckets: u32,
    copy: u8,
    entries: &[(&[u8], u32)],
) -> u32 {
    let map = e.mem.alloc(0x14);
    let table = e.mem.alloc(buckets * 4);
    set(e, map, vtable_addr);
    set(e, map + 4, buckets);
    set(e, map + 8, table);
    set(e, map + 0xc, entries.len() as u32);
    e.mem.set_u8(map + 0x10, copy);
    for &(key_bytes, val) in entries {
        let key = alloc_cstr(e, key_bytes);
        let b = u32::from(key_bytes.first().copied().unwrap_or(0)) % buckets;
        let item = e.mem.alloc(0xc);
        let old = e.mem.u32(table + b * 4);
        set(e, item, old);
        set(e, item + 4, key);
        set(e, item + 8, val);
        set(e, table + b * 4, item);
    }
    map
}

fn make_pointer_list(e: &mut Engine, list_addr: u32, elements: &[u32]) {
    let mut prev = 0u32;
    let mut head = 0u32;
    for &elem in elements {
        let node = e.mem.alloc(0xc);
        set(e, node, 0);
        set(e, node + 4, prev);
        set(e, node + 8, elem);
        if prev != 0 {
            set(e, prev, node);
        } else {
            head = node;
        }
        prev = node;
    }
    set(e, list_addr, head);
    set(e, list_addr + 4, prev);
    set(e, list_addr + 8, elements.len() as u32);
}

fn setup_recreate_shader(
    e: &mut Engine,
    case: &Case,
    handle_slot: u32,
    recreate_slot: u32,
) -> Vec<u32> {
    const HANDLE_FN: u32 = 0x00ff_9100;
    const CREATOR_FN: u32 = 0x00ff_9104;
    const RECREATE_FN: u32 = 0x00ff_9108;
    setup_world(e);
    let mode = case.word(0);
    if mode != 0 {
        set(e, FACTORY_INSTANCE, 0x4500_0000);
    }
    let creator = e.mem.alloc(0x10);
    let creator_vt = vtable(e, &[(recreate_slot, RECREATE_FN)]);
    set(e, creator, creator_vt);
    let shader = e.mem.alloc(0x10);
    let shader_vt = vtable(e, &[(handle_slot, HANDLE_FN), (0x6c, CREATOR_FN)]);
    set(e, shader, shader_vt);
    e.register_double(HANDLE_FN, move |_, _| {
        ret(if mode == 2 { 0xbeef } else { 0 })
    });
    e.register_double(CREATOR_FN, move |_, _| {
        ret(if mode >= 4 { creator } else { 0 })
    });
    e.register_double(RECREATE_FN, move |e, a| {
        log_word(e, a[1]);
        ret(u32::from(mode == 5))
    });
    vec![if mode == 1 { 0 } else { shader }]
}

fn setup_shader_lookup(e: &mut Engine, case: &Case, map_off: u32) -> Vec<u32> {
    setup_world(e);
    let factory = e.mem.alloc(0x1c);
    let mode = case.word(0);
    if mode != 0 {
        let map = make_string_map(e, 0x010f_0f10, 7, 0, &[(b"hit_vs", 0x7777)]);
        set(e, factory + map_off, map);
    }
    let name = alloc_cstr(e, if mode == 2 { b"hit_vs" } else { b"miss_vs" });
    vec![factory, name]
}

fn setup_map_destruct(e: &mut Engine, case: &Case, vt: u32) -> Vec<u32> {
    setup_world(e);
    let map = make_string_map(
        e,
        vt,
        4,
        case.word(0) as u8,
        &[(b"alpha", 0x10), (b"beta", 0x20), (b"a2", 0x30)],
    );
    vec![map]
}

fn setup_map_deleting(e: &mut Engine, case: &Case, vt: u32) -> Vec<u32> {
    setup_world(e);
    let map = make_string_map(e, vt, 4, 1, &[(b"one", 0x11), (b"two", 0x22)]);
    vec![map, case.word(0)]
}

fn setup_remove_shader(e: &mut Engine, case: &Case, map_off: u32) -> Vec<u32> {
    const GET_NAME_FN: u32 = 0x00ff_9140;
    setup_world(e);
    let mode = case.word(0);
    let factory = e.mem.alloc(0x1c);
    if mode != 0 {
        set(e, FACTORY_INSTANCE, factory);
    }
    if mode == 4 {
        let map = make_string_map(e, 0x010f_0f10, 5, 0, &[(b"s0", 0x5000)]);
        set(e, factory + map_off, map);
    }
    let name = alloc_cstr(e, b"s0");
    let shader = e.mem.alloc(0x10);
    let vt = vtable(e, &[(0x50, GET_NAME_FN)]);
    set(e, shader, vt);
    e.register_double(GET_NAME_FN, move |_, _| {
        ret(if mode == 2 { 0 } else { name })
    });
    vec![if mode == 1 { 0 } else { shader }]
}

fn setup_insert_shader(e: &mut Engine, case: &Case, map_off: u32) -> Vec<u32> {
    const GET_NAME_FN: u32 = 0x00ff_9140;
    setup_world(e);
    let mode = case.word(0);
    let factory = e.mem.alloc(0x1c);
    if mode != 1 {
        let map = make_string_map(e, 0x010f_0f10, 5, 0, &[]);
        set(e, factory + map_off, map);
    }
    let name = alloc_cstr(e, b"new_shader");
    let shader = e.mem.alloc(0x10);
    let vt = vtable(e, &[(0x50, GET_NAME_FN)]);
    set(e, shader, vt);
    e.register_double(GET_NAME_FN, move |_, _| ret(name));
    vec![factory, if mode == 0 { 0 } else { shader }]
}

#[test]
fn pointer_list_remove_head_one_and_two_nodes() {
    Diff::new(entry!(
        0x00ae_7f90,
        pf::pointer_list_remove_head(Ptr<_>) -> u32
    ))
    .factory_families()
    .inputs(&[Input::Of(&[1, 2])])
    .setup(|e, case| {
        setup_world(e);
        let list = e.mem.alloc(0xc);
        if case.word(0) == 1 {
            make_pointer_list(e, list, &[0x1111]);
        } else {
            make_pointer_list(e, list, &[0x1111, 0x2222]);
        }
        vec![list]
    })
    .run()
    .assert_same();
}

#[test]
fn get_and_delete_instance() {
    Diff::new(entry!(0x00e9_2eb0, pf::get_instance() -> u32))
        .factory_families()
        .inputs(&[Input::Of(&[0, 0x4400_0100])])
        .setup(|e, case| {
            setup_world(e);
            set(e, FACTORY_INSTANCE, case.word(0));
            Vec::new()
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e9_2ec0, pf::delete_instance()))
        .factory_families()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            setup_world(e);
            if case.word(0) != 0 {
                let vt = vtable(e, &[(0, MAP_VT_DELETE)]);
                let inst = e.mem.alloc(0x1c);
                set(e, inst, vt);
                set(e, FACTORY_INSTANCE, inst);
            }
            Vec::new()
        })
        .run()
        .assert_same();
}

#[test]
fn recreate_vertex_and_pixel_shaders() {
    Diff::new(entry!(0x00e9_2ee0, pf::recreate_vertex_shader(u32) -> u8))
        .factory_families()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| setup_recreate_shader(e, case, 0x84, 0x1c))
        .run()
        .assert_same();

    Diff::new(entry!(0x00e9_2f30, pf::recreate_pixel_shader(u32) -> u8))
        .factory_families()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| setup_recreate_shader(e, case, 0x7c, 0x20))
        .run()
        .assert_same();
}

#[test]
fn set_renderer_all_device_transitions() {
    const ADD_REF_FN: u32 = 0x00ff_9120;
    const RELEASE_FN: u32 = 0x00ff_9124;

    Diff::new(entry!(0x00e9_2f70, pf::set_renderer(u32)))
        .factory_families()
        .inputs(&[Input::Flag, Input::Flag, Input::Flag])
        .setup(|e, case| {
            setup_world(e);
            e.register(ADD_REF_FN, |e, a| {
                log_word(e, 0xA000_0001);
                log_word(e, a[0]);
                Ret::default()
            });
            e.register(RELEASE_FN, |e, a| {
                log_word(e, 0xA000_0002);
                log_word(e, a[0]);
                Ret::default()
            });
            let com_vt = vtable(e, &[(4, ADD_REF_FN), (8, RELEASE_FN)]);
            if case.word(1) != 0 {
                let old_dev = e.mem.alloc(0x10);
                set(e, old_dev, com_vt);
                set(e, FACTORY_DEVICE, old_dev);
            }
            let renderer = if case.word(0) != 0 {
                let r = e.mem.alloc(0x900);
                if case.word(2) != 0 {
                    let dev = e.mem.alloc(0x10);
                    set(e, dev, com_vt);
                    set(e, r + 0x288, dev);
                }
                set(e, r + 0x8b8, 0x5566_7788);
                r
            } else {
                0
            };
            vec![renderer]
        })
        .run()
        .assert_same();
}

#[test]
fn directory_iteration_first_and_next() {
    Diff::new(entry!(
        0x00e9_2fe0,
        pf::get_first_program_directory(Ptr<_>, u32) -> u32
    ))
    .factory_families()
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, case| {
        setup_world(e);
        let factory = e.mem.alloc(0x1c);
        if case.word(0) == 2 {
            make_pointer_list(e, factory + 8, &[0x1001, 0x2002]);
        }
        let pos = e.mem.alloc(4);
        vec![factory, pos]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_3000,
        pf::get_next_program_directory(u32) -> u32
    ))
    .factory_families()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_world(e);
        let pos = e.mem.alloc(4);
        if case.word(0) != 0 {
            let n2 = e.mem.alloc(0xc);
            set(e, n2 + 8, 0x4444);
            let n1 = e.mem.alloc(0xc);
            set(e, n1, n2);
            set(e, n1 + 8, 0x3333);
            set(e, pos, n1);
        }
        vec![pos]
    })
    .run()
    .assert_same();
}

#[test]
fn get_vertex_and_pixel_shader_lookup() {
    Diff::new(entry!(
        0x00e9_3020,
        pf::get_vertex_shader(Ptr<_>, u32) -> u32
    ))
    .goes_by_address(&[0x00a5_3c30])
    .factory_families()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| setup_shader_lookup(e, case, 0x14))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_3060,
        pf::get_pixel_shader(Ptr<_>, u32) -> u32
    ))
    .goes_by_address(&[0x00a5_3c30])
    .factory_families()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| setup_shader_lookup(e, case, 0x18))
    .run()
    .assert_same();
}

#[test]
fn resolve_shader_file_name_success_and_failure_paths() {
    Diff::new(entry!(
        0x00e9_30a0,
        pf::resolve_shader_file_name(u32, u32, u32) -> bool
    ))
    .factory_families()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        setup_world(e);
        let mode = case.word(0);
        let file = alloc_cstr(e, b"water.hlsl");
        let out_path = e.mem.alloc(0x104);
        e.register_double(FILE_ACCESS_FN, move |e, a| {
            let p = e.mem.cstr(a[0]);
            let ok = (mode == 0 && p == b"water.hlsl") || (mode == 3 && p == b"shaders/water.hlsl");
            ret(u32::from(ok))
        });
        if mode >= 2 {
            let factory = e.mem.alloc(0x1c);
            set(e, FACTORY_INSTANCE, factory);
            match mode {
                2 => {}
                3 => {
                    let d0 = alloc_cstr(e, b"");
                    let d1 = alloc_cstr(e, b"data");
                    let d2 = alloc_cstr(e, b"shaders/");
                    make_pointer_list(e, factory + 8, &[d0, d1, d2]);
                }
                4 => {
                    let d0 = alloc_cstr(e, b"data\\");
                    let d1 = alloc_cstr(e, b"alt");
                    make_pointer_list(e, factory + 8, &[d0, d1]);
                }
                _ => {
                    let d0 = alloc_cstr(e, b"miss");
                    make_pointer_list(e, factory + 8, &[d0, 0]);
                }
            }
        }
        vec![file, out_path, 0x104]
    })
    .run()
    .assert_same();
}

#[test]
fn unregister_and_get_and_destroy_shader_creator_map() {
    Diff::new(entry!(0x00e9_3260, pf::unregister_shader_creator(u32)))
        .goes_by_address(&[0x00a5_3c30])
        .factory_families()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            setup_world(e);
            let mode = case.word(0);
            if mode == 1 {
                let map = make_string_map(e, 0x010f_0f50, 5, 1, &[]);
                set(e, CREATOR_MAP_SLOT, map);
            } else if mode == 2 {
                let map = make_string_map(
                    e,
                    0x010f_0f50,
                    5,
                    1,
                    &[(b"hlsl", 0x9001), (b"vsh", 0x9002), (b"psh", 0x9001)],
                );
                set(e, CREATOR_MAP_SLOT, map);
            }
            vec![0x9001]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e9_32f0, pf::get_shader_creator(u32) -> u32))
        .goes_by_address(&[0x00a5_3c30])
        .factory_families()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
        .setup(|e, case| {
            setup_world(e);
            let mode = case.word(0);
            if mode != 0 {
                let map =
                    make_string_map(e, 0x010f_0f50, 7, 1, &[(b"hlsl", 0x1111), (b"vsh", 0x2222)]);
                set(e, CREATOR_MAP_SLOT, map);
            }
            let name = match mode {
                1 => 0,
                2 => alloc_cstr(e, b""),
                3 => alloc_cstr(e, b"Test.HLSL"),
                4 => alloc_cstr(e, b"VSH"),
                _ => alloc_cstr(e, b"Other.FX"),
            };
            vec![name]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e9_33d0, pf::destroy_shader_creator_map()))
        .goes_by_address(&[0x00a5_3c30])
        .factory_families()
        .setup(|e, _| {
            setup_world(e);
            let map = make_string_map(e, 0x010f_0f50, 5, 1, &[(b"hlsl", 0x3333)]);
            set(e, CREATOR_MAP_SLOT, map);
            Vec::new()
        })
        .run()
        .assert_same();
}

#[test]
fn string_map_destructors_and_value_ops() {
    Diff::new(entry!(0x00e9_3400, pf::vertex_shader_map_destruct(Ptr<_>)))
        .factory_families()
        .inputs(&[Input::Flag])
        .setup(|e, case| setup_map_destruct(e, case, 0x010f_0e30))
        .run()
        .assert_same();

    Diff::new(entry!(0x00e9_34d0, pf::pixel_shader_map_destruct(Ptr<_>)))
        .factory_families()
        .inputs(&[Input::Flag])
        .setup(|e, case| setup_map_destruct(e, case, 0x010f_0e90))
        .run()
        .assert_same();

    Diff::new(entry!(0x00e9_3540, pf::creator_map_destruct(Ptr<_>)))
        .factory_families()
        .inputs(&[Input::Flag])
        .setup(|e, case| setup_map_destruct(e, case, 0x010f_0ef0))
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e9_3470,
        pf::string_map_set_value(Ptr<_>, u32, u32, u32)
    ))
    .factory_families()
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        setup_world(e);
        let map = make_string_map(e, 0x010f_0f50, 4, case.word(0) as u8, &[]);
        let item = e.mem.alloc(0xc);
        let key = alloc_cstr(e, b"shader_key");
        vec![map, item, key, 0x5678]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e9_35b0, pf::string_map_clear_value(Ptr<_>, u32)))
        .factory_families()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            setup_world(e);
            let map = make_string_map(e, 0x010f_0f50, 4, case.word(0) as u8, &[]);
            let item = e.mem.alloc(0xc);
            let key = alloc_cstr(e, b"owned");
            set(e, item + 4, key);
            vec![map, item]
        })
        .run()
        .assert_same();
}

#[test]
fn map_scalar_deleting_destructors() {
    Diff::new(entry!(
        0x00e9_35d0,
        pf::vertex_map_base_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .factory_families()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| setup_map_deleting(e, case, 0x010f_0df0))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_3610,
        pf::vertex_pointer_map_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .factory_families()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| setup_map_deleting(e, case, 0x010f_0e10))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_3650,
        pf::vertex_shader_map_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .factory_families()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| setup_map_deleting(e, case, 0x010f_0e30))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_3670,
        pf::pixel_map_base_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .factory_families()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| setup_map_deleting(e, case, 0x010f_0e50))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_36b0,
        pf::pixel_pointer_map_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .factory_families()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| setup_map_deleting(e, case, 0x010f_0e70))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_36f0,
        pf::pixel_shader_map_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .factory_families()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| setup_map_deleting(e, case, 0x010f_0e90))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_3710,
        pf::creator_map_base_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .factory_families()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| setup_map_deleting(e, case, 0x010f_0eb0))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_3750,
        pf::creator_pointer_map_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .factory_families()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| setup_map_deleting(e, case, 0x010f_0ed0))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_3ab0,
        pf::creator_map_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .factory_families()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| setup_map_deleting(e, case, 0x010f_0ef0))
    .run()
    .assert_same();
}

#[test]
fn remove_and_insert_shaders_in_maps() {
    Diff::new(entry!(0x00e9_3790, pf::remove_vertex_shader_from_map(u32)))
        .factory_families()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| setup_remove_shader(e, case, 0x14))
        .run()
        .assert_same();

    Diff::new(entry!(0x00e9_37c0, pf::remove_pixel_shader_from_map(u32)))
        .factory_families()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| setup_remove_shader(e, case, 0x18))
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e9_37f0,
        pf::insert_vertex_shader_into_map(Ptr<_>, u32)
    ))
    .factory_families()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| setup_insert_shader(e, case, 0x14))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_3820,
        pf::insert_pixel_shader_into_map(Ptr<_>, u32)
    ))
    .factory_families()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| setup_insert_shader(e, case, 0x18))
    .run()
    .assert_same();
}

#[test]
fn create_vertex_and_pixel_shader_from_buffer() {
    const CREATE_VS_FN: u32 = 0x00ff_9160;
    const CREATE_PS_FN: u32 = 0x00ff_9164;
    const GET_NAME_FN: u32 = 0x00ff_9168;

    Diff::new(entry!(
        0x00e9_3850,
        pf::create_vertex_shader_from_buffer(
            u32, u32, u32, u32, u32, u32, u32, u32, u32, u32
        ) -> u32
    ))
    .goes_by_address(&[0x00a5_3c30])
    .factory_families()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        setup_world(e);
        let mode = case.word(0);
        let factory = e.mem.alloc(0x1c);
        let vs_map = if mode == 3 {
            make_string_map(e, 0x010f_0f10, 5, 0, &[(b"cached_vs", 0x8888)])
        } else {
            make_string_map(e, 0x010f_0f10, 5, 0, &[])
        };
        set(e, factory + 0x14, vs_map);
        if mode != 0 {
            set(e, FACTORY_INSTANCE, factory);
        }
        let created_name = alloc_cstr(e, b"fresh_vs");
        let created_shader = e.mem.alloc(0x10);
        let shader_vt = vtable(e, &[(0x50, GET_NAME_FN)]);
        set(e, created_shader, shader_vt);
        e.register_double(GET_NAME_FN, move |_, _| ret(created_name));
        let creator = e.mem.alloc(0x10);
        let creator_vt = vtable(e, &[(0x10, CREATE_VS_FN)]);
        set(e, creator, creator_vt);
        e.register_double(CREATE_VS_FN, move |e, a| {
            log_word(e, a[1]);
            log_word(e, a[2]);
            ret(created_shader)
        });
        if mode == 5 {
            let cmap = make_string_map(e, 0x010f_0f50, 5, 1, &[(b"hlsl", creator)]);
            set(e, CREATOR_MAP_SLOT, cmap);
        }
        let code = if mode == 1 {
            0
        } else {
            alloc_cstr(e, b"vs_code")
        };
        let size = if mode == 2 { 0 } else { 16 };
        let kind = alloc_cstr(e, b"HLSL");
        let name = alloc_cstr(e, if mode == 3 { b"cached_vs" } else { b"fresh_vs" });
        let entry = alloc_cstr(e, b"main");
        let target = alloc_cstr(e, b"vs_3_0");
        vec![code, size, kind, name, entry, target, 0x11, 0x22, 1, 1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_38e0,
        pf::create_pixel_shader_from_buffer(u32, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .goes_by_address(&[0x00a5_3c30])
    .factory_families()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, case| {
        setup_world(e);
        let mode = case.word(0);
        let factory = e.mem.alloc(0x1c);
        let ps_map = if mode == 3 {
            make_string_map(e, 0x010f_0f30, 5, 0, &[(b"cached_ps", 0x9999)])
        } else {
            make_string_map(e, 0x010f_0f30, 5, 0, &[])
        };
        set(e, factory + 0x18, ps_map);
        if mode != 0 {
            set(e, FACTORY_INSTANCE, factory);
        }
        let created_name = alloc_cstr(e, b"fresh_ps");
        let created_shader = e.mem.alloc(0x10);
        let shader_vt = vtable(e, &[(0x50, GET_NAME_FN)]);
        set(e, created_shader, shader_vt);
        e.register_double(GET_NAME_FN, move |_, _| ret(created_name));
        let creator = e.mem.alloc(0x10);
        let creator_vt = vtable(e, &[(0x18, CREATE_PS_FN)]);
        set(e, creator, creator_vt);
        e.register_double(CREATE_PS_FN, move |e, a| {
            log_word(e, a[1]);
            log_word(e, a[2]);
            ret(created_shader)
        });
        if mode == 5 {
            let cmap = make_string_map(e, 0x010f_0f50, 5, 1, &[(b"hlsl", creator)]);
            set(e, CREATOR_MAP_SLOT, cmap);
        }
        let code = if mode == 1 {
            0
        } else {
            alloc_cstr(e, b"ps_code")
        };
        let size = if mode == 2 { 0 } else { 16 };
        let kind = alloc_cstr(e, b"HLSL");
        let name = alloc_cstr(e, if mode == 3 { b"cached_ps" } else { b"fresh_ps" });
        let entry = alloc_cstr(e, b"main");
        let target = alloc_cstr(e, b"ps_3_0");
        vec![code, size, kind, name, entry, target, 1]
    })
    .run()
    .assert_same();
}

#[test]
fn add_remove_and_remove_all_program_directories() {
    Diff::new(entry!(0x00e9_3960, pf::add_program_directory(Ptr<_>, u32)))
        .factory_families()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, case| {
            setup_world(e);
            let mode = case.word(0);
            let factory = e.mem.alloc(0x1c);
            if mode == 2 || mode == 4 {
                let existing = alloc_cstr(e, b"Data\\Shaders");
                make_pointer_list(e, factory + 8, &[existing]);
            }
            let dir = match mode {
                0 => 0,
                1 => alloc_cstr(e, b""),
                2 => alloc_cstr(e, b"data/shaders"),
                _ => alloc_cstr(e, b"Mods/Shaders/"),
            };
            vec![factory, dir]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e9_3bb0,
        pf::remove_program_directory(Ptr<_>, u32)
    ))
    .factory_families()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_world(e);
        let mode = case.word(0);
        let factory = e.mem.alloc(0x1c);
        let d0 = alloc_cstr(e, b"Alpha\\One");
        let d1 = alloc_cstr(e, b"Beta\\Two");
        let d2 = alloc_cstr(e, b"Gamma\\Three");
        make_pointer_list(e, factory + 8, &[d0, d1, d2]);
        let dir = match mode {
            0 => 0,
            1 => alloc_cstr(e, b""),
            2 => alloc_cstr(e, b"Delta/Four"),
            _ => alloc_cstr(e, b"beta/two"),
        };
        vec![factory, dir]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_3cc0,
        pf::remove_all_program_directories(Ptr<_>)
    ))
    .factory_families()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, case| {
        setup_world(e);
        let factory = e.mem.alloc(0x1c);
        match case.word(0) {
            0 => {}
            1 => {
                let d1 = alloc_cstr(e, b"mid");
                let d2 = alloc_cstr(e, b"tail");
                make_pointer_list(e, factory + 8, &[0, d1, d2]);
            }
            _ => {
                let d0 = alloc_cstr(e, b"head");
                let d1 = alloc_cstr(e, b"tail");
                make_pointer_list(e, factory + 8, &[d0, d1]);
            }
        }
        vec![factory]
    })
    .run()
    .assert_same();
}

#[test]
fn construct_destruct_and_creator_map_lifecycle() {
    Diff::new(entry!(0x00e9_3ad0, pf::construct(Ptr<_>) -> Ptr<_>))
        .factory_families()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, case| {
            setup_world(e);
            let mode = case.word(0);
            let counter = e.mem.alloc(4);
            e.register_double(MEMORY_MANAGER_ALLOCATE, move |e, a| {
                let n = e.mem.u32(counter);
                set(e, counter, n + 1);
                if (mode == 1 && n == 0) || (mode == 2 && n == 1) {
                    ret(0)
                } else {
                    ret(e.mem.alloc(a[1].max(4)))
                }
            });
            let factory = e.mem.alloc(0x1c);
            vec![factory]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e9_3d80, pf::create_shader_creator_map()))
        .factory_families()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            setup_world(e);
            if case.word(0) == 0 {
                e.register(MEMORY_MANAGER_ALLOCATE, |_, _| ret(0));
            }
            Vec::new()
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e9_3df0, pf::ensure_shader_creator_map()))
        .factory_families()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            setup_world(e);
            if case.word(0) != 0 {
                set(e, CREATOR_MAP_SLOT, 0x4555_0000);
            }
            Vec::new()
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e9_3e00, pf::destruct(Ptr<_>)))
        .factory_families()
        .inputs(&[Input::Flag])
        .setup(|e, case| {
            setup_world(e);
            let factory = e.mem.alloc(0x1c);
            if case.word(0) != 0 {
                let vs = make_string_map(e, 0x010f_0f10, 4, 0, &[(b"v", 1)]);
                let ps = make_string_map(e, 0x010f_0f30, 4, 0, &[(b"p", 2)]);
                set(e, factory + 0x14, vs);
                set(e, factory + 0x18, ps);
                let d0 = alloc_cstr(e, b"dir0");
                make_pointer_list(e, factory + 8, &[d0, 0]);
            }
            vec![factory]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e9_3e70,
        pf::register_shader_creator(Ptr, u32) -> bool
    ))
    .factory_families()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, case| {
        setup_world(e);
        let mode = case.word(0);
        if mode == 3 {
            let map = make_string_map(e, 0x010f_0f50, 7, 1, &[]);
            set(e, CREATOR_MAP_SLOT, map);
        }
        let name = match mode {
            0 => 0,
            1 => alloc_cstr(e, b"Bad.Name"),
            _ => alloc_cstr(e, b"NiHLSL"),
        };
        vec![name, 0x7777]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_3f30,
        pf::scalar_deleting_destructor(Ptr<_>, u32) -> Ptr<_>
    ))
    .factory_families()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, case| {
        setup_world(e);
        let factory = e.mem.alloc(0x1c);
        let d0 = alloc_cstr(e, b"shaders");
        make_pointer_list(e, factory + 8, &[d0]);
        vec![factory, case.word(0)]
    })
    .run()
    .assert_same();
}
