//! Differential tests for `NiGPUProgramCache` (`gamebryo-026`, 33 functions).

use super::math_world::object_world;
use crate::configure::Configure;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::nimain::{gpu_program_cache, NIMAIN};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const VALIDATE_DIRECTORY_CELL: u32 = 0x011a_c230;
const OVERWRITE_DEPRECATED: u32 = 0x011c_2fdd;
const TEXT_CACHE_FILE: u32 = 0x0110_1394;

const FIXED_STRING_ASSIGN: u32 = 0x00a2_e750;
const GET_FIXED_STRING: u32 = 0x00a5_b690;
const LOAD_FLAG_BYTE: u32 = 0x00a5_7580;
const LOAD_VERSION_WORD: u32 = 0x00a5_75b0;
const PROGRAM_ASSIGN: u32 = 0x00a5_f860;
const BSPLINE_DEGREE3_BASIS: u32 = 0x00a6_2660;
const FREE_STRING_ARRAY: u32 = 0x00a6_44a0;
const STREAM_READ_PLAIN: u32 = 0x00a8_d8b0;
const MAP_REMOVE_ALL: u32 = 0x00aa_01f0;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_STRICMP: u32 = 0x00aa_1360;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const FILE_GET_FILE: u32 = 0x00aa_1a20;
const FILE_ACCESS: u32 = 0x00aa_1a30;
const RESOURCE_GET_FIELD_20: u32 = 0x00aa_1ac0;
const CREATE_DIRECTORY: u32 = 0x00aa_1bb0;
const PATH_CONVERT_TO_ABS: u32 = 0x00aa_2ba0;
const PATH_IS_RELATIVE: u32 = 0x00aa_2cc0;
const PATH_GET_CWD: u32 = 0x00aa_2d10;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;
const RESOURCE_GET_FIELD_1C: u32 = 0x00be_0ad0;
const HAVOK_ELEM_TYPE: u32 = 0x00db_bc00;
const MAP_SET_AT: u32 = 0x00e8_e1d0;
const RESOURCE_SET_ADD: u32 = 0x00e8_ea60;
const SAVE_HEADER_BYTES: u32 = 0x00e9_84d0;
const MEMSET: u32 = 0x00ec_61c0;
const RES_GET_18: u32 = 0x00ee_a520;
const RES_GET_28: u32 = 0x00ee_a530;
const RES_SET_1C: u32 = 0x00ee_a540;
const RES_SET_20: u32 = 0x00ee_a550;
const RES_SET_24: u32 = 0x00ee_a560;
const RES_SET_28: u32 = 0x00ee_a570;
const RES_CONSTRUCT: u32 = 0x00ee_a580;
const RES_STR_1: u32 = 0x00ee_a650;
const RES_STR_2: u32 = 0x00ee_a690;
const RES_STR_3: u32 = 0x00ee_a6d0;
const RES_STR_4: u32 = 0x00ee_a710;

const VTABLE: u32 = 0x00fd_a000;
const VALIDATE_TARGET: u32 = 0x00ff_6600;
const READ_DOUBLE: u32 = 0x00ff_6604;
const WRITE_DOUBLE: u32 = 0x00ff_6608;

fn slot_addr(offset: u32) -> u32 {
    0x00ff_6700 + offset
}

fn setup_cache_world(e: &mut Engine) -> u32 {
    object_world(e);
    e.map(0x0110_1000, 0x1000);
    e.map(0x011a_c000, 0x1000);
    e.map(0x011c_2000, 0x1000);
    e.mem.write(TEXT_CACHE_FILE, b"NiGPUProgram Cache File\0");
    let empty_block = e.mem.alloc(0x20);
    let empty = empty_block + 8;
    e.mem.set_u32(EMPTY_FIXED_STRING, empty);
    e.set_global(VALIDATE_DIRECTORY_CELL, VALIDATE_TARGET);
    e.register(VALIDATE_TARGET, |_, _| 1u32.into_ret());

    let slots: Vec<u32> = (0..0x28).map(|i| slot_addr(i * 4)).collect();
    e.put_vtable(VTABLE, &slots);
    for i in 0..0x28u32 {
        e.register(slot_addr(i * 4), |_, _| 1u32.into_ret());
    }

    e.register(GET_FIXED_STRING, |e, a| {
        let block = e.mem.alloc(0x40);
        e.mem.set_u32(block, 1);
        if a[0] != 0 {
            for i in 0..0x30u32 {
                let b = e.mem.u8(a[0] + i);
                e.mem.set_u8(block + 8 + i, b);
                if b == 0 {
                    break;
                }
            }
        }
        (block + 8).into_ret()
    });
    e.register(MEMORY_MANAGER_ALLOCATE, |e, a| {
        e.mem.alloc(a[1].max(4)).into_ret()
    });
    e.register(MEMORY_MANAGER_FREE, |_, _| Ret::default());
    e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    e.register(NI_FREE, |_, _| Ret::default());
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    e.register(NI_SIZED_DELETE, |_, _| Ret::default());
    e.register(MAP_REMOVE_ALL, |_, _| Ret::default());
    e.register(0x0040_1050, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u32(a[0] + i * a[1], e.mem.u32(0x0109_b220));
        }
        Ret::default()
    });
    e.register(FREE_STRING_ARRAY, |_, _| Ret::default());
    e.register(CREATE_DIRECTORY, |_, _| 1u32.into_ret());
    e.register(MEMSET, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1].to_le_bytes()[0]);
        }
        a[0].into_ret()
    });
    e.register(WRITE_DOUBLE, |_, a| a[2].into_ret());
    e.register(SAVE_HEADER_BYTES, |_, _| Ret::default());
    e.register(LOAD_FLAG_BYTE, |_, _| Ret::default());
    e.register(LOAD_VERSION_WORD, |e, a| {
        e.mem.set_u32(a[1], 5);
        Ret::default()
    });
    e.register(STREAM_READ_PLAIN, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[1] + i, b'x');
        }
        Ret::default()
    });
    e.register(NI_STRICMP, |_, _| 0u32.into_ret());
    e.register(RESOURCE_SET_ADD, |_, _| Ret::default());
    e.register(MAP_SET_AT, |_, _| Ret::default());
    e.register(PROGRAM_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    e.register_double(RES_CONSTRUCT, move |e, a| {
        e.mem.set_u32(a[0], VTABLE);
        e.mem.set_u32(a[0] + 4, 0);
        for off in [8u32, 0x0c, 0x10, 0x14, 0x18] {
            e.mem.set_u32(a[0] + off, empty);
        }
        a[0].into_ret()
    });
    for addr in [
        RES_STR_1, RES_STR_2, RES_STR_3, RES_STR_4, RES_SET_1C, RES_SET_20, RES_SET_24, RES_SET_28,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    empty
}

fn make_handle(e: &mut Engine, text: &[u8], count: u32) -> u32 {
    let block = e.mem.alloc(u32::try_from(text.len()).unwrap() + 12);
    e.mem.set_u32(block, count);
    e.mem.set_cstr(block + 8, text);
    block + 8
}

fn make_bucket_handle(e: &mut Engine, bucket: u32, size: u32) -> u32 {
    let block = e.mem.alloc(size + 0x20);
    let start = block + 8;
    let handle = start + (bucket + size - start % size) % size;
    e.mem.set_u32(handle - 8, 2);
    handle
}

fn make_object(e: &mut Engine, size: u32, count: u32) -> u32 {
    let obj = e.mem.alloc(size.max(8));
    e.mem.set_u32(obj, VTABLE);
    e.mem.set_u32(obj + 4, count);
    obj
}

fn make_cache(e: &mut Engine, empty: u32) -> u32 {
    let this = e.mem.alloc(0x3c);
    e.mem.set_u32(this, VTABLE);
    for off in [0x18u32, 0x1c, 0x20, 0x24] {
        e.mem.set_u32(this + off, empty);
    }
    e.mem.set_u32(this + 0x34, 7);
    this
}

fn make_stream(e: &mut Engine) -> u32 {
    let stream = e.mem.alloc(0x20);
    e.mem.set_u32(stream, VTABLE);
    e.mem.set_u32(stream + 8, READ_DOUBLE);
    e.mem.set_u32(stream + 0x0c, WRITE_DOUBLE);
    stream
}

fn make_map(e: &mut Engine, map: u32, buckets: u32, items: &[(u32, u32, u32)]) -> Vec<u32> {
    let table = e.mem.alloc(buckets * 4);
    e.mem.set_u32(map + 4, buckets);
    e.mem.set_u32(map + 8, table);
    items
        .iter()
        .map(|&(bucket, key, value)| {
            let item = e.mem.alloc(0x0c);
            let head = e.mem.u32(table + bucket * 4);
            e.mem.set_u32(item, head);
            e.mem.set_u32(item + 4, key);
            e.mem.set_u32(item + 8, value);
            e.mem.set_u32(table + bucket * 4, item);
            item
        })
        .collect()
}

fn install_read_queue(e: &mut Engine, chunks: Vec<Vec<u8>>) {
    let queue = Rc::new(RefCell::new(VecDeque::from(chunks)));
    e.register_double(READ_DOUBLE, move |e, a| {
        let chunk = queue.borrow_mut().pop_front().unwrap_or_default();
        let len = u32::try_from(chunk.len()).unwrap();
        e.mem.write(a[1], &chunk);
        len.into_ret()
    });
}

#[test]
fn cache_accessors_and_validate_directory() {
    Diff::new(entry!(
        0x00aa_1ab0,
        gpu_program_cache::validate_directory(Ptr) -> bool
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_cache_world(e);
        let ans = c.word(0);
        e.register_double(VALIDATE_TARGET, move |_, _| ans.into_ret());
        let path = make_handle(e, b"shaders", 1);
        vec![path]
    })
    .run()
    .assert_same();

    let configure = |diff: Diff| {
        diff.family(&NIMAIN).setup(|e, _| {
            let empty = setup_cache_world(e);
            vec![make_cache(e, empty)]
        })
    };
    Diff::new(
        entry!(0x00ee_8a70, gpu_program_cache::get_valid_compile_targets_for_platform(Ptr) -> Ptr),
    )
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(0x00ee_8a80, gpu_program_cache::get_shader_profile(Ptr) -> Ptr))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_8a90, gpu_program_cache::get_working_directory(Ptr) -> Ptr))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_a4f0, gpu_program_cache::resource_field_0c(Ptr) -> Ptr))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_a500, gpu_program_cache::resource_field_10(Ptr) -> Ptr))
        .with(configure)
        .run()
        .assert_same();

    let configure = |diff: Diff| {
        diff.family(&NIMAIN)
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(|e, c| {
                let empty = setup_cache_world(e);
                let this = make_cache(e, empty);
                let byte = c.word(0).to_le_bytes()[0];
                e.mem.set_u8(this + 0x39, byte);
                e.mem.set_u8(this + 0x3a, byte);
                vec![this]
            })
    };
    Diff::new(entry!(0x00ee_8aa0, gpu_program_cache::is_loaded(Ptr) -> u8))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00ee_8ab0, gpu_program_cache::is_locked(Ptr) -> u8))
        .with(configure)
        .run()
        .assert_same();
}

#[test]
fn cache_map_and_set_operations() {
    Diff::new(entry!(
        0x00ee_8ac0,
        gpu_program_cache::map_get_first_pos(Ptr) -> u32
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_cache_world(e);
        let map = e.mem.alloc(0x10);
        if c.word(0) != 0 {
            make_map(e, map, 5, &[(3, 13, 0x100), (2, 12, 0x200)]);
        } else {
            make_map(e, map, 5, &[]);
        }
        vec![map]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_8e10,
        gpu_program_cache::string_set_remove_all(Ptr)
    ))
    .family(&NIMAIN)
    .setup(|e, _| {
        setup_cache_world(e);
        let set = e.mem.alloc(0x0c);
        let elems = e.mem.alloc(0x0c);
        let h0 = make_handle(e, b"vs_3_0", 2);
        let h2 = make_handle(e, b"ps_3_0", 2);
        e.mem.set_u32(elems, h0);
        e.mem.set_u32(elems + 4, 0);
        e.mem.set_u32(elems + 8, h2);
        e.mem.set_u32(set, elems);
        e.mem.set_u32(set + 4, 3);
        e.mem.set_u32(set + 8, 2);
        vec![set]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_8e70,
        gpu_program_cache::clear(Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[MAP_REMOVE_ALL])
    .setup(|e, _| {
        let empty = setup_cache_world(e);
        let this = make_cache(e, empty);
        e.mem.set_u8(this + 0x39, 1);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_8e90,
        gpu_program_cache::map_get_at(Ptr, Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_cache_world(e);
        let map = e.mem.alloc(0x10);
        let d0 = make_object(e, 0x18, 1);
        let d1 = make_object(e, 0x18, 2);
        make_map(e, map, 5, &[(2, 7, d0), (2, 12, d1)]);
        let key = e.mem.alloc(4);
        let value = e.mem.alloc(4);
        e.mem.set_u32(key, if c.word(0) != 0 { 12 } else { 17 });
        e.mem.set_u32(value, d0);
        vec![map, key, value]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_8f10,
        gpu_program_cache::map_get_next(Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let empty = setup_cache_world(e);
        let map = e.mem.alloc(0x10);
        let k0 = make_bucket_handle(e, 1, 7);
        let k1 = make_bucket_handle(e, 1, 7);
        let k2 = make_bucket_handle(e, 5, 7);
        let d0 = make_object(e, 0x18, 2);
        let d1 = make_object(e, 0x18, 2);
        let items = make_map(e, map, 7, &[(1, k0, d0), (1, k1, d1), (5, k2, 0)]);
        let pos = e.mem.alloc(4);
        let key = e.mem.alloc(4);
        let value = e.mem.alloc(4);
        let start = match c.word(0) {
            0 => items[1],
            1 => items[0],
            _ => items[2],
        };
        e.mem.set_u32(pos, start);
        e.mem.set_u32(key, empty);
        e.mem.set_u32(value, d0);
        vec![map, pos, key, value]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_8fe0,
        gpu_program_cache::resource_set_remove_at(Ptr, u32)
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_cache_world(e);
        let o0 = make_object(e, 8, 1);
        let o1 = make_object(e, 8, 2);
        let o2 = make_object(e, 8, 1);
        let elems = e.mem.alloc(0x0c);
        e.mem.set_u32(elems, o0);
        e.mem.set_u32(elems + 4, o1);
        e.mem.set_u32(elems + 8, o2);
        let set = e.mem.alloc(0x0c);
        e.mem.set_u32(set, elems);
        e.mem.set_u32(set + 8, 3);
        vec![set, c.word(0)]
    })
    .run()
    .assert_same();

    let configure = |diff: Diff| {
        diff.family(&NIMAIN)
            .goes_by_address(&[MAP_REMOVE_ALL, NI_FREE])
            .inputs(&[Input::Flag])
            .setup(|e, c| {
                setup_cache_world(e);
                let map = e.mem.alloc(0x10);
                e.mem.set_u32(map + 8, 0x00f1_0000);
                vec![map, c.word(0)]
            })
    };
    Diff::new(entry!(0x00ee_9070, gpu_program_cache::map_base_scalar_deleting_destructor(Ptr, u32) -> Ptr)).with(configure).run().assert_same();
    Diff::new(
        entry!(0x00ee_90b0, gpu_program_cache::map_scalar_deleting_destructor(Ptr, u32) -> Ptr),
    )
    .with(configure)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_99b0,
        gpu_program_cache::map_new_item(Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_cache_world(e);
        if c.word(0) == 0 {
            e.map(0, 0x1000);
            e.register(MEMORY_MANAGER_ALLOCATE, |_, _| 0u32.into_ret());
        }
        vec![0x00f1_0000]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_99d0,
        gpu_program_cache::map_delete_item(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let empty = setup_cache_world(e);
        let item = e.mem.alloc(0x0c);
        e.mem.set_u32(item + 4, empty);
        if c.word(0) != 0 {
            let key = make_handle(e, b"prog", 2);
            let val = make_object(e, 8, 1);
            e.mem.set_u32(item + 4, key);
            e.mem.set_u32(item + 8, val);
        }
        vec![0x00f1_0000, item]
    })
    .run()
    .assert_same();
}

#[test]
fn cache_paths_and_directory_checks() {
    Diff::new(entry!(
        0x00ee_8af0,
        gpu_program_cache::set_working_directory(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        PATH_IS_RELATIVE,
        PATH_GET_CWD,
        PATH_CONVERT_TO_ABS,
        FIXED_STRING_ASSIGN,
    ])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let empty = setup_cache_world(e);
        let this = make_cache(e, empty);
        let old = make_handle(e, b"old", 2);
        let new = make_handle(e, b"new", 2);
        let abs = make_handle(e, b"/abs/new", 1);
        e.mem.set_u32(this + 0x1c, old);
        let given = e.mem.alloc(4);
        e.mem.set_u32(given, if c.word(0) == 0 { old } else { new });
        let is_rel = u32::from(c.word(0) >= 2);
        let cwd_ok = u32::from(c.word(0) != 2);
        let conv_ok = u32::from(c.word(0) != 3);
        e.register_double(PATH_IS_RELATIVE, move |_, _| is_rel.into_ret());
        e.register_double(PATH_GET_CWD, move |_, _| cwd_ok.into_ret());
        e.register_double(PATH_CONVERT_TO_ABS, move |_, _| conv_ok.into_ret());
        e.register_double(FIXED_STRING_ASSIGN, move |e, a| {
            e.mem.set_u32(a[0], abs);
            a[0].into_ret()
        });
        vec![this, given]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_8c10,
        gpu_program_cache::compute_full_filename(Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[PATH_CONVERT_TO_ABS])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let empty = setup_cache_world(e);
        let this = make_cache(e, empty);
        let old_path = make_handle(e, b"old_path", 2);
        e.mem.set_u32(this + 0x20, old_path);
        e.mem.set_u8(this + 0x39, 1);
        if c.word(0) != 0 {
            let dir = make_handle(e, b"dir", 1);
            let file = make_handle(e, b"cache.bin", 1);
            e.mem.set_u32(this + 0x1c, dir);
            e.mem.set_u32(this + 0x18, file);
            e.register(PATH_CONVERT_TO_ABS, |e, a| {
                e.mem.set_cstr(a[0], b"dir/cache.bin");
                1u32.into_ret()
            });
        }
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_8d20,
        gpu_program_cache::ensure_working_directory(Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[CREATE_DIRECTORY])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let empty = setup_cache_world(e);
        let this = make_cache(e, empty);
        if c.word(0) > 0 {
            let dir = make_handle(e, b"shaders", 1);
            e.mem.set_u32(this + 0x1c, dir);
        }
        let valid = u32::from(c.word(0) == 1);
        let created = u32::from(c.word(0) == 2);
        e.register_double(VALIDATE_TARGET, move |_, _| valid.into_ret());
        e.register_double(CREATE_DIRECTORY, move |_, _| created.into_ret());
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn cache_prune_and_string_io() {
    Diff::new(entry!(
        0x00ee_90f0,
        gpu_program_cache::prune_unused_constants(Ptr, Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[MEMSET])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_cache_world(e);
        let program = make_object(e, 8, 1);
        let n0 = make_handle(e, b"alpha", 1);
        let n1 = make_handle(e, b"beta", 1);
        let count = if c.word(0) != 0 { 2u32 } else { 0u32 };
        e.register_double(slot_addr(0x48), move |_, _| count.into_ret());
        e.register_double(slot_addr(0x4c), move |_, a| {
            (if a[1] == 0 { n0 } else { n1 }).into_ret()
        });
        let beta_copy = make_handle(e, b"beta", 1);
        let gamma = make_handle(e, b"gamma", 1);
        let vars = [beta_copy, 0, gamma, n0];
        let elems = e.mem.alloc(0x10);
        for (i, var) in vars.into_iter().enumerate() {
            let idx = u32::try_from(i).unwrap();
            let res = if i == 1 {
                0
            } else {
                let r = make_object(e, 0x20, 1);
                e.mem.set_u32(r + 0x14, var);
                r
            };
            e.mem.set_u32(elems + idx * 4, res);
        }
        let set = e.mem.alloc(0x0c);
        e.mem.set_u32(set, elems);
        e.mem.set_u32(set + 8, 4);
        vec![0x5555, program, set]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_9230,
        gpu_program_cache::save_string(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_cache_world(e);
        let stream = make_stream(e);
        let text = if c.word(0) != 0 {
            make_handle(e, b"abc", 1)
        } else {
            0
        };
        vec![stream, text]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_92d0,
        gpu_program_cache::load_string(Ptr, Ptr, u32) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[STREAM_READ_PLAIN])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_cache_world(e);
        let stream = make_stream(e);
        let buf = e.mem.alloc(0x10);
        e.mem.write(buf, &[0xcc; 0x10]);
        let len_word = if c.word(0) == 3 { 3u32 } else { 0u32 };
        install_read_queue(e, vec![len_word.to_le_bytes().to_vec()]);
        match c.word(0) {
            0 => vec![stream, buf, 0],
            1 => vec![stream, 0, 0x10],
            _ => vec![stream, buf, 0x10],
        }
    })
    .run()
    .assert_same();
}

#[test]
fn cache_load_save_append_and_entries() {
    Diff::new(entry!(
        0x00ee_8d60,
        gpu_program_cache::append_entry(Ptr, Ptr, Ptr) -> u8
    ))
    .family(&NIMAIN)
    .goes_by_address(&[FILE_ACCESS, FILE_GET_FILE])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let empty = setup_cache_world(e);
        let this = make_cache(e, empty);
        if c.word(0) > 0 {
            let path = make_handle(e, b"cache.bin", 1);
            e.mem.set_u32(this + 0x20, path);
        }
        let file = make_object(e, 0x10, 1);
        let mode = c.word(0);
        e.register_double(FILE_ACCESS, move |_, a| {
            let ok = match mode {
                1 => a[1] == 0,
                2 => a[1] == 1,
                _ => a[1] == 0,
            };
            u32::from(ok).into_ret()
        });
        e.register_double(FILE_GET_FILE, move |_, _| {
            (if mode == 3 { 0 } else { file }).into_ret()
        });
        e.register_double(slot_addr(4), move |_, _| {
            (if mode == 4 { 2u32 } else { 1u32 }).into_ret()
        });
        e.register_double(slot_addr(0x6c), move |_, _| u32::from(mode != 2).into_ret());
        e.register(slot_addr(0x88), |_, _| 0x0e01u32.into_ret());
        vec![this, 0x11, 0x22]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_9350,
        gpu_program_cache::load(Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        FILE_GET_FILE,
        STREAM_READ_PLAIN,
        NI_STRICMP,
        CREATE_DIRECTORY,
    ])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .goes_by_address(&[0x00a5_7580, 0x00a5_75b0])
    .setup(|e, c| {
        let empty = setup_cache_world(e);
        let this = make_cache(e, empty);
        let dir = make_handle(e, b"dir", 1);
        let path = make_handle(e, b"path", 1);
        if c.word(0) > 0 {
            e.mem.set_u32(this + 0x1c, dir);
            e.mem.set_u32(this + 0x20, path);
        }
        if c.word(0) == 1 {
            e.mem.set_u8(this + 0x39, 1);
        }
        let file = make_stream(e);
        e.register_double(FILE_GET_FILE, move |_, _| file.into_ret());
        let mode = c.word(0);
        e.register_double(NI_STRICMP, move |_, _| u32::from(mode == 2).into_ret());
        e.register_double(LOAD_VERSION_WORD, move |e, a| {
            e.mem.set_u32(a[1], if mode == 3 { 4 } else { 5 });
            Ret::default()
        });
        e.mem.set_u8(OVERWRITE_DEPRECATED, 1);
        let profile_slot = e.mem.alloc(4);
        let profile = make_handle(e, b"vs_3_0", 1);
        e.mem.set_u32(profile_slot, profile);
        e.register_double(slot_addr(0x54), move |_, _| profile_slot.into_ret());
        e.register(slot_addr(0x1c), |_, _| 2u32.into_ret());
        e.register(slot_addr(0x0c), |e, a| {
            let at = e.mem.u32(a[0] + 0x10);
            e.mem.set_u32(a[0] + 0x10, at + 1);
            at.into_ret()
        });
        e.register_double(slot_addr(0x8c), move |e, a| {
            if mode == 4 {
                return 0u32.into_ret();
            }
            if e.mem.u32(a[1] + 0x10) == 2 {
                e.mem.set_u8(a[2], 1);
            }
            1u32.into_ret()
        });
        install_read_queue(e, vec![0u32.to_le_bytes().to_vec(); 3]);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_9620,
        gpu_program_cache::save(Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[FILE_GET_FILE, CREATE_DIRECTORY, SAVE_HEADER_BYTES])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let empty = setup_cache_world(e);
        let this = make_cache(e, empty);
        if c.word(0) > 0 {
            let dir = make_handle(e, b"dir", 1);
            let path = make_handle(e, b"path", 1);
            e.mem.set_u32(this + 0x1c, dir);
            e.mem.set_u32(this + 0x20, path);
        }
        let file = make_stream(e);
        e.register_double(FILE_GET_FILE, move |_, _| file.into_ret());
        let good = u32::from(c.word(0) == 2);
        e.register_double(slot_addr(4), move |_, _| good.into_ret());
        let platform = make_handle(e, b"xenon", 1);
        let code = make_handle(e, b"id", 1);
        let profile = make_handle(e, b"vs_3_0", 1);
        let profile_slot = e.mem.alloc(4);
        e.mem.set_u32(profile_slot, profile);
        e.register_double(slot_addr(0x64), move |_, _| platform.into_ret());
        e.register_double(slot_addr(0x60), move |_, _| code.into_ret());
        e.register_double(slot_addr(0x54), move |_, _| profile_slot.into_ret());
        let desc = make_object(e, 0x18, 2);
        let key = make_handle(e, b"prog", 2);
        make_map(e, this + 8, 3, &[(key % 3, key, desc)]);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_97e0,
        gpu_program_cache::save_entry(Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        BSPLINE_DEGREE3_BASIS,
        RES_GET_18,
        RESOURCE_GET_FIELD_20,
        HAVOK_ELEM_TYPE,
        RES_GET_28,
    ])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let empty = setup_cache_world(e);
        let this = make_cache(e, empty);
        let file = make_stream(e);
        let res = make_object(e, 0x30, 1);
        for (off, txt) in [
            (8u32, &b"n"[..]),
            (0x0c, &b"s"[..]),
            (0x10, &b"t"[..]),
            (0x14, &b"v"[..]),
            (0x18, &b"d"[..]),
        ] {
            let h = make_handle(e, txt, 1);
            e.mem.set_u32(res + off, h);
        }
        e.register(BSPLINE_DEGREE3_BASIS, |_, a| (a[0] + 8).into_ret());
        e.register(RES_GET_18, |_, a| (a[0] + 0x18).into_ret());
        e.register(RESOURCE_GET_FIELD_1C, |_, _| 0x10u32.into_ret());
        e.register(RESOURCE_GET_FIELD_20, |_, _| 0x20u32.into_ret());
        e.register(HAVOK_ELEM_TYPE, |_, _| 0x30u32.into_ret());
        e.register(RES_GET_28, |_, _| 0x40u32.into_ret());
        let ok = c.word(0);
        e.register_double(slot_addr(0x90), move |_, _| ok.into_ret());
        let desc = make_object(e, 0x18, 1);
        let elems = e.mem.alloc(4);
        e.mem.set_u32(elems, res);
        e.mem.set_u32(desc + 8, 0x00f2_0000);
        e.mem.set_u32(desc + 0x0c, elems);
        e.mem.set_u32(desc + 0x14, 1);
        let name = make_handle(e, b"entry", 1);
        let name_slot = e.mem.alloc(4);
        e.mem.set_u32(name_slot, name);
        vec![this, file, desc, name_slot]
    })
    .goes_by_address(&[0x00be_0ad0])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_9cc0,
        gpu_program_cache::load_entry(Ptr, Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        STREAM_READ_PLAIN,
        NI_NEW,
        PROGRAM_ASSIGN,
        RES_CONSTRUCT,
        RES_STR_1,
        RES_STR_2,
        RES_STR_3,
        RES_STR_4,
        RES_SET_1C,
        RES_SET_20,
        RES_SET_24,
        RES_SET_28,
        RESOURCE_SET_ADD,
        MAP_SET_AT,
    ])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let empty = setup_cache_world(e);
        let this = make_cache(e, empty);
        let mode = c.word(0);
        if mode == 3 {
            let existing = make_handle(e, b"xxx", 2);
            let old_desc = make_object(e, 0x18, 2);
            e.register_double(GET_FIXED_STRING, move |_, _| existing.into_ret());
            make_map(e, this + 8, 3, &[(existing % 3, existing, old_desc)]);
        } else {
            make_map(e, this + 8, 3, &[]);
        }
        let stream = make_stream(e);
        e.register_double(slot_addr(0x94), move |e, a| {
            if mode == 2 {
                return 0u32.into_ret();
            }
            e.mem.set_u32(a[3], 0x00f3_0000);
            1u32.into_ret()
        });
        let version = if mode == 1 { 6u32 } else { 7u32 };
        let mut chunks = vec![
            version.to_le_bytes().to_vec(),
            3u32.to_le_bytes().to_vec(),
            1u32.to_le_bytes().to_vec(),
        ];
        for text in [&b"a"[..], b"bc", b"", b"d", b"e"] {
            chunks.push(u32::try_from(text.len()).unwrap().to_le_bytes().to_vec());
            if !text.is_empty() {
                chunks.push(text.to_vec());
            }
        }
        for w in 0x30u32..0x34 {
            chunks.push(w.to_le_bytes().to_vec());
        }
        install_read_queue(e, chunks);
        let flag = e.mem.alloc(4);
        vec![this, stream, flag]
    })
    .run()
    .assert_same();
}

#[test]
fn cache_find_construct_and_destruct() {
    Diff::new(entry!(
        0x00ee_9b10,
        gpu_program_cache::find_cached_program(Ptr, Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[RESOURCE_SET_ADD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let empty = setup_cache_world(e);
        let this = make_cache(e, empty);
        let desc = make_object(e, 0x18, 2);
        let elems = e.mem.alloc(8);
        e.mem.set_u32(desc + 8, 0x00f4_0000);
        e.mem.set_u32(desc + 0x0c, elems);
        e.mem.set_u32(desc + 0x14, 2);
        let handle = make_handle(e, b"prog", 2);
        e.register_double(GET_FIXED_STRING, move |_, _| handle.into_ret());
        make_map(e, this + 8, 1, &[(0, handle, desc)]);
        let name = if c.word(0) != 0 {
            make_handle(e, b"prog", 1)
        } else {
            0
        };
        vec![this, name, 0x00f5_0000]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_9bf0,
        gpu_program_cache::construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, MEMSET, 0x0040_1050])
    .setup(|e, _| {
        setup_cache_world(e);
        let this = e.mem.alloc(0x3c);
        vec![this, 9, 0x101, 0x200]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00ee_9a60, gpu_program_cache::destruct(Ptr)))
        .goes_by_address(&[FREE_STRING_ARRAY])
        .family(&NIMAIN)
        .goes_by_address(&[MAP_REMOVE_ALL, NI_FREE])
        .setup(|e, _| {
            let empty = setup_cache_world(e);
            let this = make_cache(e, empty);
            let targets = e.mem.alloc(8);
            let h = make_handle(e, b"vs_3_0", 2);
            e.mem.set_u32(targets, h);
            e.mem.set_u32(this + 0x28, targets);
            e.mem.set_u32(this + 0x2c, 2);
            let path = make_handle(e, b"cache.bin", 2);
            e.mem.set_u32(this + 0x20, path);
            e.mem.set_u32(this + 0x10, 0x00f6_0000);
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00ee_9ca0,
        gpu_program_cache::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .goes_by_address(&[FREE_STRING_ARRAY])
    .family(&NIMAIN)
    .goes_by_address(&[MAP_REMOVE_ALL, NI_FREE, NI_SIZED_DELETE])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let empty = setup_cache_world(e);
        let this = make_cache(e, empty);
        e.mem.set_u32(this + 0x10, 0x00f6_0000);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}
