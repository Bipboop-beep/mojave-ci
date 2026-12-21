//! Differential tests for `NiSkinPartition` and `NiSkinPartition::Partition` (`gamebryo-032`,
//! 39 functions).

use super::math_world::{make_viewer_strings, object_viewer_doubles, ROUNDING_BY_THREAD};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::nimain::{skin_partition, NIMAIN};
use std::cell::RefCell;
use std::rc::Rc;

const NI_SKIN_PARTITION_RTTI: u32 = 0x011f_5b1c;
const NI_OBJECT_RTTI: u32 = 0x011f_4418;
const RENDERER_SINGLETON: u32 = 0x011f_4748;
const POOL_LOCK: u32 = 0x011c_5f80;
const POOL_LOCK_COUNT: u32 = 0x011c_5f84;
const POOL_FREE_LIST: u32 = 0x011c_5f58;

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const MEMORY_MANAGER_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_DEALLOCATE: u32 = 0x00aa_4060;
const CONSTRUCT_ARRAY: u32 = 0x0040_1050;
const LOCK_ENTER: u32 = 0x0040_fbf0;
const MAP_REMOVE_ALL: u32 = 0x00b6_01a0;
const INT_MAP_SET_AT: u32 = 0x00b5_7ea0;
const INT_MAP_GET_AT: u32 = 0x00a5_3c30;
const INT_MAP_REMOVE_ALL: u32 = 0x0043_8af0;
const NOTHING_STUB: u32 = 0x00a8_9af0;
const MEMSET: u32 = 0x00ec_61c0;
const QSORT: u32 = 0x00ec_6f20;
const BSEARCH: u32 = 0x00ec_716d;
const WORD_SET_REALLOC: u32 = 0x00a3_11e0;
const FORMAT_PRINTF: u32 = 0x0040_6d00;
const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;

const NEGATIVE_FLOAT_MAX: u32 = 0x0101_5f5c;
const POSITIVE_FLOAT_MAX: u32 = 0x0101_6970;

const FAKE_STREAM_READ: u32 = 0x00ff_6200;
const FAKE_STREAM_WRITE: u32 = 0x00ff_6204;
const FAKE_STREAM_REGISTER: u32 = 0x00ff_6208;
const FAKE_RENDERER_PURGE: u32 = 0x00ff_620c;
const FAKE_PARTITION_VDTOR: u32 = 0x00ff_6210;
const FAKE_GET_RTTI_A: u32 = 0x00ff_6214;
const FAKE_GET_RTTI_B: u32 = 0x00ff_6218;
const FAKE_HASH: u32 = 0x00ff_621c;
const FAKE_KEYS_EQ: u32 = 0x00ff_6220;
const FAKE_NEW_ITEM: u32 = 0x00ff_6224;
const FAKE_SET_VALUE: u32 = 0x00ff_6228;
const FAKE_GET_TRIANGLE: u32 = 0x00ff_622c;

const PARTITION_SIZE: u32 = 0x2c;
const PART_BONES: u32 = 0x04;
const PART_WEIGHTS: u32 = 0x08;
const PART_VERTEX_MAP: u32 = 0x0c;
const PART_BONE_PALETTE: u32 = 0x10;
const PART_TRI_LIST: u32 = 0x14;
const PART_STRIP_LENGTHS: u32 = 0x18;
const PART_VERTICES: u32 = 0x1c;
const PART_TRIANGLES: u32 = 0x1e;
const PART_BONE_COUNT: u32 = 0x20;
const PART_STRIPS: u32 = 0x22;
const PART_BONES_PER_VERTEX: u32 = 0x24;

fn register_ref_globals(e: &mut Engine) {
    e.map(0x011f_4000, 0x2000);
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let v = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], v);
        v.into_ret()
    });
}

fn register_heap_and_crt(e: &mut Engine) {
    e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register(NI_FREE, |_, _| Ret::default());
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register(NI_SIZED_DELETE, |_, _| Ret::default());
    e.register(MEMORY_MANAGER_ALLOCATE, |e, a| {
        e.mem.alloc(a[1].max(1)).into_ret()
    });
    e.register(MEMORY_MANAGER_DEALLOCATE, |_, _| Ret::default());
    e.register(MEMSET, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0].wrapping_add(i), a[1].to_le_bytes()[0]);
        }
        a[0].into_ret()
    });
    e.register(QSORT, |e, a| {
        let (base, count, width) = (a[0], a[1], a[2]);
        if width == 2 {
            let mut vals: Vec<u16> = (0..count).map(|i| e.mem.u16(base + 2 * i)).collect();
            vals.sort_unstable();
            for (i, v) in vals.into_iter().enumerate() {
                e.mem.set_u16(base + 2 * i as u32, v);
            }
        } else {
            let mut pairs: Vec<(u32, u32)> = (0..count)
                .map(|i| (e.mem.u32(base + 8 * i), e.mem.u32(base + 8 * i + 4)))
                .collect();
            pairs.sort_by(|x, y| {
                f32::from_bits(y.1)
                    .partial_cmp(&f32::from_bits(x.1))
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            for (i, (k, w)) in pairs.into_iter().enumerate() {
                e.mem.set_u32(base + 8 * i as u32, k);
                e.mem.set_u32(base + 8 * i as u32 + 4, w);
            }
        }
        Ret::default()
    });
    e.register(BSEARCH, |e, a| {
        let (key_ptr, base, count) = (a[0], a[1], a[2]);
        let key = e.mem.u16(key_ptr);
        for i in 0..count {
            let slot = base.wrapping_add(2 * i);
            if e.mem.u16(slot) == key {
                return slot.into_ret();
            }
        }
        0u32.into_ret()
    });
    e.register(WORD_SET_REALLOC, |e, a| {
        let (set, size) = (a[0], a[1]);
        let arr = if size != 0 {
            let arr = e.mem.alloc(size * 4);
            let old = e.mem.u32(set);
            let count = e.mem.u32(set + 8);
            for i in 0..count {
                let w = e.mem.u32(old + i * 4);
                e.mem.set_u32(arr + i * 4, w);
            }
            arr
        } else {
            0
        };
        e.mem.set_u32(set, arr);
        e.mem.set_u32(set + 4, size);
        Ret::default()
    });
}

fn register_map_vtables(e: &mut Engine) {
    e.register(FAKE_HASH, |e, a| {
        let buckets = e.mem.u32(a[0] + 4).max(1);
        (a[1] % buckets).into_ret()
    });
    e.register(FAKE_KEYS_EQ, |_, a| u32::from(a[1] == a[2]).into_ret());
    e.register(FAKE_NEW_ITEM, |e, _| e.mem.alloc(12).into_ret());
    e.register(FAKE_SET_VALUE, |e, a| {
        e.mem.set_u32(a[1] + 4, a[2]);
        e.mem.set_u32(a[1] + 8, a[3]);
        Ret::default()
    });
    e.register(MAP_REMOVE_ALL, |e, a| {
        let map = a[0];
        let buckets = e.mem.u32(map + 4);
        let arr = e.mem.u32(map + 8);
        for i in 0..buckets {
            e.mem.set_u32(arr + i * 4, 0);
        }
        e.mem.set_u32(map + 0x0c, 0);
        Ret::default()
    });
    e.register(INT_MAP_REMOVE_ALL, |e, a| {
        let map = a[0];
        let buckets = e.mem.u32(map + 4);
        let arr = e.mem.u32(map + 8);
        for i in 0..buckets {
            e.mem.set_u32(arr + i * 4, 0);
        }
        e.mem.set_u32(map + 0x0c, 0);
        Ret::default()
    });
    e.register(INT_MAP_SET_AT, |e, a| {
        let (map, key, val) = (a[0], a[1], a[2]);
        let buckets = e.mem.u32(map + 4).max(1);
        let bucket = key % buckets;
        let head_slot = e.mem.u32(map + 8) + bucket * 4;
        let item = e.mem.alloc(12);
        e.mem.set_u32(item, e.mem.u32(head_slot));
        e.mem.set_u32(item + 4, key);
        e.mem.set_u32(item + 8, val);
        e.mem.set_u32(head_slot, item);
        let c = e.mem.u32(map + 0x0c) + 1;
        e.mem.set_u32(map + 0x0c, c);
        Ret::default()
    });
    e.register(INT_MAP_GET_AT, |e, a| {
        let (map, key, out) = (a[0], a[1], a[2]);
        let buckets = e.mem.u32(map + 4).max(1);
        let mut item = e.mem.u32(e.mem.u32(map + 8) + (key % buckets) * 4);
        while item != 0 {
            if e.mem.u32(item + 4) == key {
                e.mem.set_u32(out, e.mem.u32(item + 8));
                return 1u32.into_ret();
            }
            item = e.mem.u32(item);
        }
        0u32.into_ret()
    });
    e.map(0x0109_e000, 0x1000);
    for vt in [0x0109_e50cu32, 0x0109_e52cu32] {
        e.mem.set_u32(vt + 0x04, FAKE_HASH);
        e.mem.set_u32(vt + 0x08, FAKE_KEYS_EQ);
        e.mem.set_u32(vt + 0x0c, FAKE_SET_VALUE);
        e.mem.set_u32(vt + 0x14, FAKE_NEW_ITEM);
    }
    e.map(0x0101_e000, 0x1000);
    for vt in [0x0101_ee00u32, 0x0101_ee20u32] {
        e.mem.set_u32(vt + 0x04, FAKE_HASH);
        e.mem.set_u32(vt + 0x08, FAKE_KEYS_EQ);
    }
}

fn make_u16_set(e: &mut Engine, values: &[u16], tag: u32) -> u32 {
    let set = e.mem.alloc(0x10);
    let arr = e.mem.alloc((values.len().max(1) * 2) as u32);
    for (i, &v) in values.iter().enumerate() {
        e.mem.set_u16(arr + 2 * i as u32, v);
    }
    e.mem.set_u32(set, arr);
    e.mem.set_u32(set + 4, values.len() as u32);
    e.mem.set_u32(set + 8, values.len() as u32);
    e.mem.set_u32(set + 0x0c, tag);
    set
}

fn make_influence_lists(e: &mut Engine, per_vertex: &[&[(u32, f32)]]) -> u32 {
    let lists = e.mem.alloc((per_vertex.len().max(1) * 12) as u32);
    for (v, pairs) in per_vertex.iter().enumerate() {
        let base = lists + (v as u32) * 12;
        let arr = e.mem.alloc((pairs.len().max(1) * 8) as u32);
        for (i, &(bone, weight)) in pairs.iter().enumerate() {
            e.mem.set_u32(arr + (i as u32) * 8, bone);
            e.mem.set_f32(arr + (i as u32) * 8 + 4, weight);
        }
        e.mem.set_u32(base, arr);
        e.mem.set_u32(base + 4, pairs.len() as u32);
        e.mem.set_u32(base + 8, pairs.len() as u32);
    }
    lists
}

fn make_geometry_data(e: &mut Engine, positions: &[[f32; 3]], triangles: &[[u16; 3]]) -> u32 {
    let tris = Rc::new(triangles.to_vec());
    let tris_cb = Rc::clone(&tris);
    e.register_double(FAKE_GET_TRIANGLE, move |e, a| {
        let tri = tris_cb[a[1] as usize];
        e.mem.set_u16(a[2], tri[0]);
        e.mem.set_u16(a[3], tri[1]);
        e.mem.set_u16(a[4], tri[2]);
        Ret::default()
    });
    let vt = e.mem.alloc(0xb4);
    e.mem.set_u32(vt + 0xac, FAKE_GET_TRIANGLE);
    let data = e.mem.alloc(0x50);
    e.mem.set_u32(data, vt);
    e.mem.set_u16(data + 8, positions.len() as u16);
    e.mem.set_u16(data + 0x40, triangles.len() as u16);
    let verts = e.mem.alloc((positions.len().max(1) * 12) as u32);
    for (i, p) in positions.iter().enumerate() {
        for axis in 0..3u32 {
            e.mem
                .set_f32(verts + (i as u32) * 12 + axis * 4, p[axis as usize]);
        }
    }
    e.mem.set_u32(data + 0x20, verts);
    data
}

fn make_stream(e: &mut Engine, version: u32, input_bytes: Vec<u8>) -> u32 {
    let in_buf = Rc::new(RefCell::new((input_bytes, 0usize)));
    let in_cb = Rc::clone(&in_buf);
    e.register_double(FAKE_STREAM_READ, move |e, a| {
        let (dst, len) = (a[1], a[2] as usize);
        let mut st = in_cb.borrow_mut();
        for i in 0..len {
            let b = st.0.get(st.1).copied().unwrap_or(0);
            st.1 += 1;
            e.mem.set_u8(dst + i as u32, b);
        }
        (len as u32).into_ret()
    });
    let out_buf: Rc<RefCell<Vec<u8>>> = Rc::new(RefCell::new(Vec::new()));
    let out_cb = Rc::clone(&out_buf);
    e.register_double(FAKE_STREAM_WRITE, move |e, a| {
        let (src, len) = (a[1], a[2] as usize);
        let mut st = out_cb.borrow_mut();
        for i in 0..len {
            st.push(e.mem.u8(src + i as u32));
        }
        (len as u32).into_ret()
    });
    let stream = e.mem.alloc(0x260);
    let input = e.mem.alloc(0x10);
    e.mem.set_u32(input + 8, FAKE_STREAM_READ);
    let output = e.mem.alloc(0x10);
    e.mem.set_u32(output + 0x0c, FAKE_STREAM_WRITE);
    e.mem.set_u32(stream + 0xd8, version);
    e.mem.set_u32(stream + 0x24c, input);
    e.mem.set_u32(stream + 0x250, output);
    stream
}

fn make_partition(e: &mut Engine, strips: &[u16], palette: Option<&[u8]>) -> u32 {
    let p = e.mem.alloc(PARTITION_SIZE);
    let bones = e.mem.alloc(4);
    e.mem.set_u16(bones, 2);
    e.mem.set_u16(bones + 2, 5);
    let vmap = e.mem.alloc(6);
    for (i, v) in [0u16, 1, 2].into_iter().enumerate() {
        e.mem.set_u16(vmap + 2 * i as u32, v);
    }
    let weights = e.mem.alloc(24);
    for i in 0..6u32 {
        e.mem.set_f32(weights + i * 4, (i + 1) as f32 * 0.125);
    }
    e.mem.set_u16(p + PART_VERTICES, 3);
    e.mem.set_u16(p + PART_TRIANGLES, 1);
    e.mem.set_u16(p + PART_BONE_COUNT, 2);
    e.mem.set_u16(p + PART_STRIPS, strips.len() as u16);
    e.mem.set_u16(p + PART_BONES_PER_VERTEX, 2);
    e.mem.set_u32(p + PART_BONES, bones);
    e.mem.set_u32(p + PART_VERTEX_MAP, vmap);
    e.mem.set_u32(p + PART_WEIGHTS, weights);
    if strips.is_empty() {
        let tris = e.mem.alloc(6);
        for (i, v) in [0u16, 1, 2].into_iter().enumerate() {
            e.mem.set_u16(tris + 2 * i as u32, v);
        }
        e.mem.set_u32(p + PART_TRI_LIST, tris);
    } else {
        let sl = e.mem.alloc((strips.len() * 2) as u32);
        let mut total = 0u32;
        for (i, &s) in strips.iter().enumerate() {
            e.mem.set_u16(sl + 2 * i as u32, s);
            total += u32::from(s);
        }
        e.mem.set_u32(p + PART_STRIP_LENGTHS, sl);
        let tris = e.mem.alloc(total.max(1) * 2);
        for i in 0..total {
            e.mem.set_u16(tris + 2 * i, (i % 3) as u16);
        }
        e.mem.set_u32(p + PART_TRI_LIST, tris);
    }
    if let Some(bytes) = palette {
        let pal = e.mem.alloc(bytes.len().max(1) as u32);
        e.mem.write(pal, bytes);
        e.mem.set_u32(p + PART_BONE_PALETTE, pal);
    }
    p
}

#[test]
fn get_rtti_construct_create_object_and_register_streamables() {
    Diff::new(entry!(0x00a8_20d0, skin_partition::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(0x00a8_1f90, skin_partition::construct(Ptr) -> Ptr))
        .family(&NIMAIN)
        .setup(|e, _| {
            register_ref_globals(e);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0x0c, 0x1234_5678);
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a8_1fb0, skin_partition::create_object() -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[NI_NEW])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            register_ref_globals(e);
            if c.word(0) == 0 {
                e.register(NI_NEW, |_, _| 0u32.into_ret());
            } else {
                e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
            }
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a8_1fe0,
        skin_partition::register_streamables(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let answer = c.word(0);
        e.register_double(FAKE_STREAM_REGISTER, move |_, _| answer.into_ret());
        let vt = e.mem.alloc(0x30);
        e.mem.set_u32(vt + 0x24, FAKE_STREAM_REGISTER);
        let stream = e.mem.alloc(0x10);
        e.mem.set_u32(stream, vt);
        let this = e.mem.alloc(0x10);
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn destruct_and_scalar_deleting_destructor() {
    Diff::new(entry!(0x00a8_24d0, skin_partition::destruct(Ptr)))
        .family(&NIMAIN)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            register_ref_globals(e);
            register_heap_and_crt(e);
            e.register(FAKE_RENDERER_PURGE, |_, _| Ret::default());
            e.register(FAKE_PARTITION_VDTOR, |_, _| Ret::default());
            let this = e.mem.alloc(0x10);
            if c.word(0) & 1 != 0 {
                let rvt = e.mem.alloc(0x108);
                e.mem.set_u32(rvt + 0x100, FAKE_RENDERER_PURGE);
                let renderer = e.mem.alloc(0x10);
                e.mem.set_u32(renderer, rvt);
                e.mem.set_u32(RENDERER_SINGLETON, renderer);
            }
            match c.word(0) {
                1 => {
                    let block = e.mem.alloc(0x34);
                    e.mem.set_u32(block, 0);
                    e.mem.set_u32(this + 0x0c, block + 4);
                }
                2 | 3 => {
                    let pvt = e.mem.alloc(0x10);
                    e.mem.set_u32(pvt, FAKE_PARTITION_VDTOR);
                    let block = e.mem.alloc(0x34);
                    e.mem.set_u32(block, 2);
                    e.mem.set_u32(block + 4, pvt);
                    e.mem.set_u32(this + 0x0c, block + 4);
                }
                _ => {}
            }
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a8_2c70,
        skin_partition::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_SIZED_DELETE])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        register_ref_globals(e);
        register_heap_and_crt(e);
        let this = e.mem.alloc(0x10);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn partition_strip_index_count_and_is_equal() {
    Diff::new(entry!(
        0x00a8_1c20,
        skin_partition::partition_strip_index_count(Ptr) -> u32
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 5])])
    .setup(|e, c| {
        let count = c.word(0);
        let p = e.mem.alloc(PARTITION_SIZE);
        let sl = e.mem.alloc(count.max(1) * 2);
        for i in 0..count {
            e.mem.set_u16(sl + i * 2, (i as u16 + 3) * 2 + 1);
        }
        e.mem.set_u16(p + PART_STRIPS, count as u16);
        e.mem.set_u32(p + PART_STRIP_LENGTHS, sl);
        vec![p]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_1c90,
        skin_partition::partition_is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10])])
    .setup(|e, c| {
        let (a, b) = match c.word(0) {
            0 => (make_partition(e, &[], None), make_partition(e, &[], None)),
            1 => (
                make_partition(e, &[3, 4, 5], Some(&[0, 1, 1, 0, 0, 1])),
                make_partition(e, &[3, 4, 5], Some(&[0, 1, 1, 0, 0, 1])),
            ),
            2 => {
                let a = make_partition(e, &[], None);
                let b = make_partition(e, &[], None);
                e.mem.set_u16(b + PART_VERTICES, 4);
                (a, b)
            }
            3 => {
                let a = make_partition(e, &[], None);
                let b = make_partition(e, &[], None);
                let bones = e.mem.u32(b + PART_BONES);
                e.mem.set_u16(bones + 2, 9);
                (a, b)
            }
            4 => {
                let a = make_partition(e, &[], None);
                let b = make_partition(e, &[], None);
                let vmap = e.mem.u32(b + PART_VERTEX_MAP);
                e.mem.set_u16(vmap + 2, 9);
                (a, b)
            }
            5 => {
                let a = make_partition(e, &[], None);
                let b = make_partition(e, &[], None);
                let w = e.mem.u32(b + PART_WEIGHTS);
                e.mem.set_f32(w + 4, 9.0);
                (a, b)
            }
            6 => {
                let a = make_partition(e, &[], None);
                let b = make_partition(e, &[], None);
                let t = e.mem.u32(b + PART_TRI_LIST);
                e.mem.set_u16(t + 4, 0);
                (a, b)
            }
            7 => (
                make_partition(e, &[3, 4], None),
                make_partition(e, &[3, 5], None),
            ),
            8 => {
                let a = make_partition(e, &[3, 4], None);
                let b = make_partition(e, &[3, 4], None);
                let t = e.mem.u32(b + PART_TRI_LIST);
                e.mem.set_u16(t + 6, 9);
                (a, b)
            }
            9 => (
                make_partition(e, &[], Some(&[0, 1, 1, 0, 0, 1])),
                make_partition(e, &[], None),
            ),
            _ => (
                make_partition(e, &[], Some(&[0, 1, 1, 0, 0, 1])),
                make_partition(e, &[], Some(&[0, 1, 1, 0, 0, 0])),
            ),
        };
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_1ff0,
        skin_partition::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let name_a = e.mem.alloc(32);
        e.mem.write(name_a, b"NiSkinPartition\0");
        let name_b = e.mem.alloc(32);
        e.mem.write(name_b, b"OtherClass\0");
        let rtti_a = e.mem.alloc(8);
        e.mem.set_u32(rtti_a, name_a);
        let rtti_b = e.mem.alloc(8);
        e.mem.set_u32(rtti_b, name_b);
        e.register_double(FAKE_GET_RTTI_A, move |_, _| rtti_a.into_ret());
        e.register_double(FAKE_GET_RTTI_B, move |_, _| rtti_b.into_ret());
        let vt_a = e.mem.alloc(0x10);
        e.mem.set_u32(vt_a + 8, FAKE_GET_RTTI_A);
        let vt_b = e.mem.alloc(0x10);
        e.mem.set_u32(vt_b + 8, FAKE_GET_RTTI_B);

        let a = e.mem.alloc(0x10);
        let b = e.mem.alloc(0x10);
        e.mem.set_u32(a, vt_a);
        e.mem.set_u32(b, if c.word(0) == 1 { vt_b } else { vt_a });
        let pa = make_partition(e, &[], None);
        let pb = make_partition(e, &[], None);
        if c.word(0) == 4 {
            e.mem.set_u16(pb + PART_VERTICES, 9);
        }
        e.mem.set_u32(a + 8, 1);
        e.mem.set_u32(a + 0x0c, pa);
        e.mem.set_u32(b + 8, if c.word(0) == 2 { 2 } else { 1 });
        e.mem.set_u32(b + 0x0c, pb);
        vec![a, if c.word(0) == 0 { 0 } else { b }]
    })
    .run()
    .assert_same();
}

#[test]
fn partition_and_skin_partition_binary_io() {
    Diff::new(entry!(
        0x00a8_2d90,
        skin_partition::partition_load_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        register_heap_and_crt(e);
        let mut bytes = Vec::new();
        let strips = if c.word(0) == 1 { 2u16 } else { 0u16 };
        for w in [2u16, 1, 2, strips, 2] {
            bytes.extend_from_slice(&w.to_le_bytes());
        }
        for bone in [3u16, 7] {
            bytes.extend_from_slice(&bone.to_le_bytes());
        }
        let version = match c.word(0) {
            0 => 0x0a00_0111, // pre-10.0.1.18 (no has-array bytes for map/weights/tris)
            _ => 0x0a00_0112,
        };
        if c.word(0) == 0 {
            for v in [0u16, 1] {
                bytes.extend_from_slice(&v.to_le_bytes());
            }
            for f in [0.5f32, 0.5, 0.25, 0.75] {
                bytes.extend_from_slice(&f.to_le_bytes());
            }
            for t in [0u16, 1, 0] {
                bytes.extend_from_slice(&t.to_le_bytes());
            }
            bytes.push(1); // has palette
            bytes.extend_from_slice(&[0, 1, 1, 0]);
        } else if c.word(0) == 1 {
            bytes.push(1); // has vmap
            for v in [0u16, 1] {
                bytes.extend_from_slice(&v.to_le_bytes());
            }
            bytes.push(1); // has weights
            for f in [0.25f32, 0.75, 0.5, 0.5] {
                bytes.extend_from_slice(&f.to_le_bytes());
            }
            for s in [2u16, 1] {
                bytes.extend_from_slice(&s.to_le_bytes());
            }
            bytes.push(1); // has tri list
            for t in [0u16, 1, 0] {
                bytes.extend_from_slice(&t.to_le_bytes());
            }
            bytes.push(0); // no palette
        } else {
            bytes.extend_from_slice(&[0, 0, 0, 0]); // all optional arrays absent
        }
        let stream = make_stream(e, version, bytes);
        let p = e.mem.alloc(PARTITION_SIZE);
        vec![p, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_30d0,
        skin_partition::partition_save_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let p = match c.word(0) {
            0 => make_partition(e, &[], None),
            1 => make_partition(e, &[3, 4], Some(&[0, 1, 1, 0, 0, 1])),
            _ => {
                let p = make_partition(e, &[], None);
                e.mem.set_u32(p + PART_VERTEX_MAP, 0);
                e.mem.set_u32(p + PART_WEIGHTS, 0);
                e.mem.set_u32(p + PART_TRI_LIST, 0);
                p
            }
        };
        let stream = make_stream(e, 0x0a00_0112, Vec::new());
        vec![p, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a8_3c30, skin_partition::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NI_ALLOC, CONSTRUCT_ARRAY])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            register_heap_and_crt(e);
            e.register(CONSTRUCT_ARRAY, |_, _| Ret::default());
            let mut bytes = Vec::new();
            let count: u32 = match c.word(0) {
                0 => 0,
                1 => 2,
                _ => {
                    e.register(MEMORY_MANAGER_ALLOCATE, |_, _| 0u32.into_ret());
                    0
                }
            };
            bytes.extend_from_slice(&count.to_le_bytes());
            for _ in 0..count {
                for w in [1u16, 1, 1, 0, 1] {
                    bytes.extend_from_slice(&w.to_le_bytes());
                }
                bytes.extend_from_slice(&5u16.to_le_bytes());
                bytes.extend_from_slice(&[0, 0, 0, 0]);
            }
            let stream = make_stream(e, 0x1402_0007, bytes);
            let this = e.mem.alloc(0x10);
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a8_3ce0, skin_partition::save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NOTHING_STUB])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            e.register(NOTHING_STUB, |_, _| Ret::default());
            let this = e.mem.alloc(0x10);
            let count = c.word(0) * 2;
            e.mem.set_u32(this + 8, count);
            if count != 0 {
                let arr = e.mem.alloc(count * PARTITION_SIZE);
                for i in 0..count {
                    let p = make_partition(e, &[], None);
                    let bytes = e.mem.bytes(p, PARTITION_SIZE);
                    e.mem.write(arr + i * PARTITION_SIZE, &bytes);
                }
                e.mem.set_u32(this + 0x0c, arr);
            }
            let stream = make_stream(e, 0x1402_0007, Vec::new());
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn bone_weight_map_operations_and_destructors() {
    Diff::new(entry!(
        0x00a8_2050,
        skin_partition::bone_weight_map_set_at(Ptr, u32, f32)
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        register_map_vtables(e);
        let map = e.mem.alloc(0x10);
        let buckets = e.mem.alloc(16);
        e.mem.set_u32(map, 0x0109_e52c);
        e.mem.set_u32(map + 4, 4);
        e.mem.set_u32(map + 8, buckets);
        let existing = e.mem.alloc(12);
        e.mem.set_u32(existing + 4, 5);
        e.mem.set_f32(existing + 8, 0.25);
        e.mem.set_u32(buckets + 4, existing);
        e.mem.set_u32(map + 0x0c, 1);
        let (key, val) = match c.word(0) {
            0 => (5u32, 0.75f32.to_bits()), // update existing
            1 => (9u32, 0.5f32.to_bits()),  // collision insert in bucket 1
            _ => (2u32, 0x7f80_0001u32),    // sNaN quieted in new bucket
        };
        vec![map, key, val]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_2600,
        skin_partition::bone_weight_map_set_value(Ptr, Ptr, u32, f32)
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(const { &[0.5f32.to_bits(), 0x7f80_0001u32] })])
    .setup(|e, c| {
        let map = e.mem.alloc(0x10);
        let item = e.mem.alloc(12);
        vec![map, item, 77, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_2620,
        skin_partition::bone_weight_map_delete_item(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[LOCK_ENTER])
    .inputs(&[Input::Of(&[1, 2])])
    .setup(|e, c| {
        e.map(0x011c_5000, 0x1000);
        e.mem.set_u32(POOL_LOCK, 0x42);
        e.mem.set_u32(POOL_LOCK_COUNT, c.word(0));
        e.mem.set_u32(POOL_FREE_LIST, 0x9999_0000);
        e.register(LOCK_ENTER, |_, _| Ret::default());
        let map = e.mem.alloc(0x10);
        let item = e.mem.alloc(12);
        e.mem.set_u32(item + 4, 11);
        e.mem.set_f32(item + 8, 0.5);
        vec![map, item]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_2670,
        skin_partition::bone_weight_map_base_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[MAP_REMOVE_ALL, NI_FREE])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        register_heap_and_crt(e);
        register_map_vtables(e);
        let map = e.mem.alloc(0x10);
        let buckets = e.mem.alloc(16);
        e.mem.set_u32(map + 4, 4);
        e.mem.set_u32(map + 8, buckets);
        vec![map, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_2cf0,
        skin_partition::bone_weight_map_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[MAP_REMOVE_ALL, NI_FREE])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        register_heap_and_crt(e);
        register_map_vtables(e);
        let map = e.mem.alloc(0x10);
        let buckets = e.mem.alloc(16);
        e.mem.set_u32(map + 4, 4);
        e.mem.set_u32(map + 8, buckets);
        vec![map, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn normalize_weights_all_lengths_and_rounding() {
    Diff::new(entry!(0x00a8_20e0, skin_partition::normalize_weights(Ptr)))
        .family(&NIMAIN)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 3, 4, 6])])
        .setup(|e, c| {
            let n = c.word(0) as usize;
            let weights = [0.1f32, 0.33333334, 0.7, 1.125, 0.2857143, 0.91];
            let pairs: Vec<(u32, f32)> = (0..n).map(|i| (i as u32, weights[i])).collect();
            let list = make_influence_lists(e, &[&pairs]);
            vec![list]
        })
        .run()
        .assert_same();
}

#[test]
fn bone_set_algebra_realloc_and_helpers() {
    Diff::new(entry!(0x00a8_33a0, skin_partition::set_init(Ptr) -> Ptr))
        .family(&NIMAIN)
        .setup(|e, _| {
            let s = e.mem.alloc(12);
            for off in [0u32, 4, 8] {
                e.mem.set_u32(s + off, 0xdead_beef);
            }
            vec![s]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a8_26b0,
        skin_partition::influence_set_realloc(Ptr, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, NI_FREE])
    .inputs(&[Input::Of(&[0, 2, 5])])
    .setup(|e, c| {
        register_heap_and_crt(e);
        let list = make_influence_lists(e, &[&[(1, 0.25), (3, 0.75)]]);
        vec![list, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_2710,
        skin_partition::u16_set_realloc(Ptr, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, NI_FREE])
    .inputs(&[Input::Of(&[0, 2, 4])])
    .setup(|e, c| {
        register_heap_and_crt(e);
        let set = make_u16_set(e, &[2, 7], 0);
        vec![set, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_2190,
        skin_partition::bone_set_is_subset(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let a = make_u16_set(e, &[1, 3, 5, 9], 0);
        let b = match c.word(0) {
            0 => make_u16_set(e, &[], 0),
            1 => make_u16_set(e, &[1, 5, 9], 0),
            2 => make_u16_set(e, &[1, 4], 0),
            _ => make_u16_set(e, &[1, 10], 0),
        };
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_21f0,
        skin_partition::bone_set_contains_list(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BSEARCH])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        register_heap_and_crt(e);
        let set = make_u16_set(e, &[1, 3, 7], 0);
        let list = match c.word(0) {
            0 => make_influence_lists(e, &[&[]]),
            1 => make_influence_lists(e, &[&[(1, 0.4), (7, 0.6)]]),
            _ => make_influence_lists(e, &[&[(1, 0.4), (5, 0.6)]]),
        };
        vec![set, list]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_2250,
        skin_partition::merge_iterator_step(Ptr) -> u16
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let s1 = make_u16_set(e, &[2, 5], 0);
        let s2 = make_u16_set(e, &[1, 5], 0);
        let it = e.mem.alloc(0x14);
        e.mem.set_u32(it + 0x0c, s1);
        e.mem.set_u32(it + 0x10, s2);
        match c.word(0) {
            0 => {
                e.mem.set_u16(it + 8, 2);
                e.mem.set_u16(it + 0x0a, 1); // second < first
            }
            1 => {
                e.mem.set_u32(it, 1);
                e.mem.set_u32(it + 4, 1);
                e.mem.set_u16(it + 8, 5);
                e.mem.set_u16(it + 0x0a, 5); // equal, both hit end -> 0xffff
            }
            2 => {
                e.mem.set_u16(it + 8, 2);
                e.mem.set_u16(it + 0x0a, 5); // first < second
            }
            _ => {
                e.mem.set_u32(it, 1);
                e.mem.set_u16(it + 8, 5);
                e.mem.set_u16(it + 0x0a, 0xffff);
            }
        }
        vec![it]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_2770,
        skin_partition::bone_set_union_size(Ptr, Ptr) -> u32
    ))
    .family(&NIMAIN)
    .setup(|e, _| {
        let a = make_u16_set(e, &[1, 4, 8], 0);
        let b = make_u16_set(e, &[2, 4, 9], 0);
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_27f0,
        skin_partition::bone_set_union_into(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, NI_FREE])
    .setup(|e, _| {
        register_heap_and_crt(e);
        let a = make_u16_set(e, &[1, 4, 8], 0);
        let b = make_u16_set(e, &[2, 4, 9], 0);
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_2890,
        skin_partition::bone_set_contains_triangle(Ptr, Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BSEARCH])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        register_heap_and_crt(e);
        let set = make_u16_set(e, &[0, 2, 4], 0);
        let corners = e.mem.alloc(6);
        for (i, v) in [0u16, 1, 2].into_iter().enumerate() {
            e.mem.set_u16(corners + 2 * i as u32, v);
        }
        let lists = if c.word(0) == 0 {
            make_influence_lists(e, &[&[(0, 1.0)], &[(2, 1.0)], &[(4, 1.0)]])
        } else {
            make_influence_lists(e, &[&[(0, 1.0)], &[(3, 1.0)], &[(4, 1.0)]])
        };
        vec![set, corners, lists]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_2c90,
        skin_partition::find_matching_bone_set(Ptr, Ptr, Ptr, Ptr, u8) -> i32
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BSEARCH])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        register_heap_and_crt(e);
        let s0 = make_u16_set(e, &[0, 1], 0);
        let s1 = make_u16_set(e, &[0, 2, 4], 0);
        let sets = e.mem.alloc(12);
        let arr = e.mem.alloc(8);
        e.mem.set_u32(arr, s0);
        e.mem.set_u32(arr + 4, s1);
        e.mem.set_u32(sets, arr);
        e.mem.set_u32(sets + 4, 2);
        e.mem.set_u32(sets + 8, 2);
        let corners = e.mem.alloc(6);
        for (i, v) in [0u16, 1, 2].into_iter().enumerate() {
            e.mem.set_u16(corners + 2 * i as u32, v);
        }
        let lists = make_influence_lists(e, &[&[(0, 1.0)], &[(2, 1.0)], &[(4, 1.0)]]);
        let used = e.mem.alloc(4);
        e.mem.set_u8(used, 1);
        e.mem.set_u8(used + 1, 0);
        vec![sets, corners, lists, used, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_2d30,
        skin_partition::add_matching_indices(Ptr, u32, Ptr, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, NI_FREE])
    .setup(|e, _| {
        register_heap_and_crt(e);
        let set = e.mem.alloc(12);
        let words = e.mem.alloc(16);
        for (i, w) in [7u32, 2, 7, 7].into_iter().enumerate() {
            e.mem.set_u32(words + 4 * i as u32, w);
        }
        vec![set, 7, words, 4]
    })
    .run()
    .assert_same();
}

#[test]
fn partition_build_vertex_map_tri_list_and_fill() {
    Diff::new(entry!(
        0x00a8_22d0,
        skin_partition::partition_build_vertex_map(Ptr, Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC])
    .setup(|e, _| {
        register_heap_and_crt(e);
        let p = e.mem.alloc(PARTITION_SIZE);
        e.mem.set_u16(p + PART_TRIANGLES, 2);
        let tris = make_u16_set(e, &[0, 1], 0);
        let data = make_geometry_data(
            e,
            &[[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 1.0, 0.0]],
            &[[0, 2, 1], [1, 2, 3]],
        );
        vec![p, tris, data]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_2400,
        skin_partition::partition_build_tri_list(Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC])
    .setup(|e, _| {
        register_heap_and_crt(e);
        let p = e.mem.alloc(PARTITION_SIZE);
        e.mem.set_u16(p + PART_TRIANGLES, 2);
        let tris = make_u16_set(e, &[0, 1], 0);
        let data = make_geometry_data(
            e,
            &[[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 1.0, 0.0]],
            &[[0, 2, 1], [1, 2, 3]],
        );
        let table = e.mem.alloc(8);
        for (i, v) in [0u16, 2, 1, 3].into_iter().enumerate() {
            e.mem.set_u16(table + 2 * i as u32, v);
        }
        vec![p, tris, data, table]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_28d0,
        skin_partition::partition_fill(Ptr, Ptr, Ptr, Ptr, Ptr, u8, u8, u8, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, NI_FREE])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        register_heap_and_crt(e);
        e.map(0x0101_5000, 0x1000);
        e.mem.set_f32(NEGATIVE_FLOAT_MAX, -f32::MAX);
        let p = e.mem.alloc(PARTITION_SIZE);
        let tris = make_u16_set(e, &[0], 0);
        let bones = make_u16_set(e, &[1, 3], 0);
        let data = make_geometry_data(
            e,
            &[[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            &[[0, 1, 2]],
        );
        let lists = make_influence_lists(
            e,
            &[&[(1, 0.3), (3, 0.7)], &[(3, 1.0)], &[(1, 0.5), (3, 0.5)]],
        );
        let (limited, palette, bpv) = match c.word(0) {
            0 => (1u32, 1u32, 3u32), // limited, padded bpv > bones.len()
            1 => (0u32, 1u32, 2u32), // unlimited with palette
            2 => (0u32, 0u32, 4u32), // unlimited without palette, padded bone count
            _ => (1u32, 0u32, 1u32), // limited, fewer bpv than influences
        };
        vec![p, tris, bones, data, lists, limited, palette, bpv, 8]
    })
    .run()
    .assert_same();
}

#[test]
fn collect_triangle_weights_and_reduce_influences() {
    Diff::new(entry!(
        0x00a8_2530,
        skin_partition::collect_triangle_weights(Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .setup(|e, _| {
        register_map_vtables(e);
        let map = e.mem.alloc(0x10);
        let buckets = e.mem.alloc(16);
        e.mem.set_u32(map, 0x0109_e52c);
        e.mem.set_u32(map + 4, 4);
        e.mem.set_u32(map + 8, buckets);
        let corners = e.mem.alloc(6);
        for (i, v) in [0u16, 1, 2].into_iter().enumerate() {
            e.mem.set_u16(corners + 2 * i as u32, v);
        }
        let lists = make_influence_lists(
            e,
            &[
                &[(1, 0.4), (2, 0.6)],
                &[(1, 0.8), (2, 0.2)],
                &[(2, f32::NAN), (3, 0.5)],
            ],
        );
        vec![0, map, corners, lists]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_33b0,
        skin_partition::reduce_influences(Ptr, Ptr, u8, u8, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, NI_FREE, MEMSET, MAP_REMOVE_ALL, QSORT])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        register_heap_and_crt(e);
        register_map_vtables(e);
        e.map(0x0101_6000, 0x1000);
        e.mem.set_f32(POSITIVE_FLOAT_MAX, f32::MAX);
        // Vertices 0 and 3 share the exact same position so equal-vertex backward/forward scans fire.
        let data = make_geometry_data(
            e,
            &[
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0],
            ],
            &[[0, 0, 1], [0, 1, 2]],
        );
        let lists = if c.word(0) == 0 {
            make_influence_lists(
                e,
                &[
                    &[(0, 0.6), (1, 0.3), (2, 0.1)],
                    &[(1, 0.5), (3, 0.5)],
                    &[(0, 0.8), (4, 0.2)],
                    &[(0, 0.7), (1, 0.2), (2, 0.1)],
                ],
            )
        } else {
            // Vertex 2 has a single low-weight bone so removing it leaves count == 0 -> returns false.
            make_influence_lists(
                e,
                &[
                    &[(0, 0.6), (1, 0.4)],
                    &[(2, 0.5), (3, 0.5)],
                    &[(4, 0.05)],
                    &[(0, 0.6), (1, 0.4)],
                ],
            )
        };
        let keep = if c.word(0) == 0 { 2u32 } else { 4u32 };
        vec![0, data, 3, keep, lists]
    })
    .run()
    .assert_same();
}

#[test]
fn merge_build_assign_partitions_and_viewer_strings() {
    Diff::new(entry!(
        0x00a8_39d0,
        skin_partition::merge_bone_sets(Ptr, u8, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, NI_FREE])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        register_heap_and_crt(e);
        let s0 = make_u16_set(e, &[0, 1], 1);
        let s1 = make_u16_set(e, &[1, 2, 3], if c.word(0) == 0 { 1 } else { 2 });
        let s2 = make_u16_set(e, &[0, 1], 1);
        let s3 = make_u16_set(e, &[5, 6], 3);
        let sets = e.mem.alloc(12);
        let arr = e.mem.alloc(16);
        for (i, ptr) in [s0, s1, s2, s3].into_iter().enumerate() {
            e.mem.set_u32(arr + 4 * i as u32, ptr);
        }
        e.mem.set_u32(sets, arr);
        e.mem.set_u32(sets + 4, 4);
        e.mem.set_u32(sets + 8, 4);
        vec![0, 4, sets]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_3d40,
        skin_partition::build_bone_sets(Ptr, Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, NI_FREE, QSORT])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        register_heap_and_crt(e);
        let data = make_geometry_data(
            e,
            &[[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 1.0, 0.0]],
            &[[0, 0, 1], [0, 1, 2], [0, 2, 3]],
        );
        let lists = make_influence_lists(
            e,
            &[&[(0, 1.0)], &[(1, 1.0)], &[(2, 1.0)], &[(1, 0.5), (3, 0.5)]],
        );
        let sets = e.mem.alloc(12);
        let words = if c.word(0) == 1 {
            let w = e.mem.alloc(16);
            for (i, tag) in [10u32, 10, 20, 20].into_iter().enumerate() {
                e.mem.set_u32(w + 4 * i as u32, tag);
            }
            w
        } else {
            0
        };
        vec![0, data, lists, sets, words]
    })
    .goes_by_address(&[0x00a3_11e0])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_4310,
        skin_partition::assign_partitions(Ptr, Ptr, u32, u8, Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, NI_FREE, MEMSET, QSORT, BSEARCH, INT_MAP_SET_AT])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .goes_by_address(&[0x00a5_3c30])
    .setup(|e, c| {
        register_heap_and_crt(e);
        register_map_vtables(e);
        let this = e.mem.alloc(0x10);
        let data = make_geometry_data(
            e,
            &[[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 1.0, 0.0]],
            &[[0, 0, 1], [0, 1, 2], [1, 2, 3]],
        );
        let lists = make_influence_lists(e, &[&[(0, 1.0)], &[(1, 1.0)], &[(2, 1.0)], &[(3, 1.0)]]);
        let sets = e.mem.alloc(12);
        let partitions_at = e.mem.alloc(4);
        let words = match c.word(0) {
            0 => 0,
            1 => {
                let w = e.mem.alloc(16);
                for (i, tag) in [10u32, 10, 120, 120].into_iter().enumerate() {
                    e.mem.set_u32(w + 4 * i as u32, tag);
                }
                w
            }
            _ => {
                // Three distinct vertex words on triangle [0, 1, 2] -> returns false.
                let w = e.mem.alloc(16);
                for (i, tag) in [10u32, 20, 30, 30].into_iter().enumerate() {
                    e.mem.set_u32(w + 4 * i as u32, tag);
                }
                w
            }
        };
        vec![this, data, 0, 4, lists, sets, partitions_at, words]
    })
    .goes_by_address(&[0x0043_8af0, 0x00a3_11e0])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_46e0,
        skin_partition::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, STRING_ARRAY_SET_AT])
    .setup(|e, _| {
        register_ref_globals(e);
        object_viewer_doubles(e);
        let obj_name = e.mem.alloc(16);
        e.mem.write(obj_name, b"NiObject\0");
        let cls_name = e.mem.alloc(24);
        e.mem.write(cls_name, b"NiSkinPartition\0");
        e.mem.set_u32(NI_OBJECT_RTTI, obj_name);
        e.mem.set_u32(NI_SKIN_PARTITION_RTTI, cls_name);
        e.register(FORMAT_PRINTF, |e, a| {
            e.mem.write(a[0], b"Partition 0 = 2 bones\0");
            21u32.into_ret()
        });
        let this = e.mem.alloc(0x10);
        let parts = e.mem.alloc(2 * PARTITION_SIZE);
        e.mem.set_u16(parts + PART_BONE_COUNT, 4);
        e.mem.set_u16(parts + PARTITION_SIZE + PART_BONE_COUNT, 7);
        e.mem.set_u32(this + 8, 2);
        e.mem.set_u32(this + 0x0c, parts);
        let strings = make_viewer_strings(e, 8, 4);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
