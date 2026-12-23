const SHADER_MODEL_011F91C0: u32 = 0x011f_91c0;

const STREAM_CONSTRUCT: u32 = 0x00a6_6150;

const BS_STREAM_DESTRUCT: u32 = 0x0043_d090;

const BS_STREAM_LOAD: u32 = 0x00c3_a8a0;

const CACHE: u32 = 0x00b5_8670;

const CACHE_FIND: u32 = 0x00e9_2760;

const CACHE_INSERT: u32 = 0x00b5_82b0;

const KIND_CAST: u32 = 0x0065_3290;

const RTTI_STRIPS: u32 = 0x011f_4a20;

const RTTI_MARKED_ROOT: u32 = 0x011f_4aa0;

const GET_TRI_LIST: u32 = 0x00a7_b850;

const GET_STRIP_LISTS: u32 = 0x00a7_5f10;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const ARRAY_CONSTRUCT: u32 = 0x0040_1050;

const MEMCPY: u32 = 0x00ec_44d0;

const NI_ALLOCATE: u32 = 0x00aa_13e0;

const SHAPE_DATA_CONSTRUCT: u32 = 0x00a8_16a0;

const STRIPS_DATA_CONSTRUCT: u32 = 0x00a9_2340;

const GET_PROPERTY: u32 = 0x00a5_9d30;

const REMOVE_PROPERTY: u32 = 0x00a5_b230;

const PROPERTY_CONSTRUCT: u32 = 0x00a5_c200;

const INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const FORMAT: u32 = 0x0040_6d00;

const CACHE_OBJECT: u32 = 0x0055_0000;

const CHILD_GEOMETRY: u32 = 0x0060_0018;

const ROOT_RTTI: u32 = 0x0060_0008;

const TOP_ROOT: u32 = 0x0060_000c;

const DELETE: u32 = 0x0060_0004;

const CLONE: u32 = 0x0060_00f4;
use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::{lod_geometry, SHADER};

fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::cell_refs::CELL_REFS)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::draw::DRAW)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::scene::SCENE)
}
fn object(e: &mut Engine, size: u32, slot: u32, target: u32) -> u32 {
    let vtable = e.mem.alloc(0x100);
    e.mem.set_u32(vtable + 4, DELETE);
    e.mem.set_u32(vtable + slot, target);
    let object = e.mem.alloc(size);
    e.mem.set_u32(object, vtable);
    object
}
fn rig(e: &mut Engine, level: u32) {
    e.map(0x011f_4000, 0x1000);
    e.map(0x011f_9000, 0x1000);
    e.mem.set_u32(SHADER_MODEL_011F91C0, level);
    e.register(STREAM_CONSTRUCT, |_, _| Ret::default());
    e.register(BS_STREAM_DESTRUCT, |_, _| Ret::default());
    e.register(CACHE, |_, _| CACHE_OBJECT.into_ret());
    e.register(CACHE_FIND, |_, _| Ret::default());
    e.register(CACHE_INSERT, |_, _| Ret::default());
    e.register(INTERLOCKED_INCREMENT, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], n);
        n.into_ret()
    });
    e.register(INTERLOCKED_DECREMENT, |e, a| {
        let n = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], n);
        n.into_ret()
    });
    e.register(DELETE, |_, _| Ret::default());
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register(NI_ALLOCATE, |e, a| e.mem.alloc(a[0]).into_ret());
    e.register(ARRAY_CONSTRUCT, |_, _| Ret::default());
    e.register(MEMCPY, |e, a| {
        for k in 0..a[2] {
            let b = e.mem.u8(a[1] + k);
            e.mem.set_u8(a[0] + k, b);
        }
        a[0].into_ret()
    });
    e.register(SHAPE_DATA_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(STRIPS_DATA_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(REMOVE_PROPERTY, |_, _| Ret::default());
    e.register(PROPERTY_CONSTRUCT, |_, _| Ret::default());
    e.register(FORMAT, |_, _| Ret::default());
    e.register(ROOT_RTTI, |_, _| Ret::default());
}
fn request(e: &mut Engine, name: u32, root: u32, key: u32) -> u32 {
    let request = e.mem.alloc(0xc);
    e.mem.set_u32(request, name);
    e.mem.set_u32(request + 4, root);
    e.mem.set_u32(request + 8, key);
    request
}
fn scene(e: &mut Engine, strips: bool) -> (u32, u32, u32) {
    let root = object(e, 0xb0, 8, ROOT_RTTI);
    let children = e.mem.alloc(8);
    let child = object(e, 0x10, 0x18, CHILD_GEOMETRY);
    e.mem.set_u32(children + 4, child);
    e.mem.set_u32(root + 0xa0, children);
    e.mem.set_u16(root + 0xa6, 2);
    let geometry = e.mem.alloc(0xc0);
    e.register_double(CHILD_GEOMETRY, move |_, _| geometry.into_ret());
    let data = e.mem.alloc(0x50);
    e.mem.set_u32(geometry + 0xb8, data);
    e.mem.set_f32(data + 0x1c, 12.5);
    e.mem.set_u16(data + 8, 2);
    for (field, size) in [(0x20u32, 0xcu32), (0x24, 0xc), (0x28, 0x10), (0x2c, 8)] {
        let array = e.mem.alloc(2 * size);
        for w in 0..(2 * size / 4) {
            e.mem.set_u32(array + 4 * w, field << 8 | w);
        }
        e.mem.set_u32(data + field, array);
    }
    let list = e.mem.alloc(6);
    e.mem.set_u16(list, 0);
    e.mem.set_u16(list + 2, 1);
    e.mem.set_u16(list + 4, 1);
    if strips {
        let lengths = e.mem.alloc(2);
        e.mem.set_u16(lengths, 3);
        e.mem.set_u32(data + 0x48, lengths);
        e.register_double(GET_STRIP_LISTS, move |_, _| list.into_ret());
    } else {
        e.mem.set_u32(data + 0x44, 3);
        e.register_double(GET_TRI_LIST, move |_, _| list.into_ret());
    }
    e.register_double(KIND_CAST, move |_, a| {
        if a[1] == RTTI_STRIPS && !strips {
            Ret::default()
        } else {
            a[0].into_ret()
        }
    });
    (root, geometry, data)
}
#[test]
fn cached_geometry() {
    for (level, key, hit) in [(0, 7, false), (1, 0, false), (1, 7, true), (1, 8, false)] {
        Diff::new(entry!(0x00b5_87c0,lod_geometry::cached_geometry(Ptr)->u32))
            .with(check)
            .setup(move |e, _| {
                rig(e, level);
                if hit {
                    let cached = object(e, 0x34, 4, DELETE);
                    e.mem.set_u32(cached + 4, 2);
                    e.register_double(CACHE_FIND, move |e, a| {
                        e.mem.set_u32(a[2], cached);
                        1u32.into_ret()
                    });
                }
                vec![request(e, 0, 0, key)]
            })
            .run()
            .assert_same();
    }
    Diff::new(entry!(0x00b5_87c0,lod_geometry::cached_geometry(Ptr)->u32))
        .with(check)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            rig(e, 1);
            let (root, _, data) = scene(e, false);
            if c.word(0) != 0 {
                // 80 copies of 822 indices exceed the 16-bit limit; 79 fit.
                let indices = e.mem.alloc(822 * 2);
                e.mem.set_u16(indices + 821 * 2, 1);
                e.mem.set_u32(data + 0x44, 822);
                e.register_double(GET_TRI_LIST, move |_, _| indices.into_ret());
            }
            let top = object(e, 0x10, 0xc, TOP_ROOT);
            e.register_double(TOP_ROOT, move |_, _| root.into_ret());
            let tops = e.mem.alloc(4);
            e.mem.set_u32(tops, top);
            e.register_double(BS_STREAM_LOAD, move |e, a| {
                e.mem.set_u32(a[0] + 0x220, tops);
                1u32.into_ret()
            });
            let texturing = object(e, 0x20, 4, DELETE);
            e.register_double(GET_PROPERTY, move |_, a| {
                if a[1] == 4 {
                    texturing.into_ret()
                } else {
                    Ret::default()
                }
            });
            let request = request(e, 0x4444, 0, 9);
            vec![request]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00b5_87c0,lod_geometry::cached_geometry(Ptr)->u32))
        .with(check)
        .setup(|e, _| {
            rig(e, 2);
            let (root, _, _) = scene(e, true);
            let rtti = e.mem.alloc(8);
            e.mem.set_u32(rtti + 4, RTTI_MARKED_ROOT);
            e.register_double(ROOT_RTTI, move |_, _| rtti.into_ret());
            let clone = object(e, 0x20, 4, DELETE);
            let shader = object(e, 0x20, 0xf4, CLONE);
            e.mem.set_u32(shader + 0x1c, 0xb);
            e.register_double(CLONE, move |_, a| {
                assert_eq!(a[1..], [0, 0]);
                clone.into_ret()
            });
            e.register_double(GET_PROPERTY, move |_, a| {
                if a[1] == 3 {
                    shader.into_ret()
                } else {
                    Ret::default()
                }
            });
            let request = request(e, 0, root, 3);
            vec![request]
        })
        .run()
        .assert_same();
}
