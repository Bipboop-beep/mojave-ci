//! Differential tests for `NiDefaultAVObjectPalette` (`gamebryo-024`, 14 functions).

use super::math_world::{
    make_stream, make_viewer_strings, object_viewer_doubles, object_world, register_stream_doubles,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::nimain::{default_av_object_palette, NIMAIN};

const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const REGISTER_NOTE: u32 = 0x00a8_4c70;
const BASE_LOAD_BINARY: u32 = 0x00a8_8a40;
const BASE_LINK_OBJECT: u32 = 0x00a7_24d0;
const BASE_IS_EQUAL: u32 = 0x00a8_8a50;
const BASE_COPY_MEMBERS: u32 = 0x00aa_1000;
const MAP_SET_AT: u32 = 0x00a6_e980;
const MAP_REMOVE_AT: u32 = 0x00aa_0250;
const MAP_REMOVE_ALL: u32 = 0x00aa_01f0;
const MAP_GET_FIRST_POS: u32 = 0x00ee_8ac0;
const CLONE_MAP_GET_AT: u32 = 0x00a5_3c30;
const FIXED_STRING_FROM: u32 = 0x00a5_b690;
const STREAM_RESOLVE_LINK_ID: u32 = 0x00a6_4620;
const STREAM_LOAD_C_STRING: u32 = 0x00a6_4ce0;
const STREAM_SAVE_C_STRING: u32 = 0x00a6_4160;
const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const MEMSET: u32 = 0x00ec_61c0;
const SPRINTF: u32 = 0x00ec_623a;
const ARRAY_SET_AT: u32 = 0x0096_ae90;

const FAKE_SET_AV_OBJECT: u32 = 0x00ff_65a0;
const FAKE_GET_AV_OBJECT: u32 = 0x00ff_65a4;
const FAKE_IS_NODE: u32 = 0x00ff_65a8;
const FAKE_READ: u32 = 0x00ff_65ac;
const FAKE_WRITE: u32 = 0x00ff_65b0;
const FAKE_SAVE_LINK: u32 = 0x00ff_65b4;

fn setup_palette_world(e: &mut Engine) -> (u32, u32) {
    object_world(e);
    register_stream_doubles(e);
    let empty = e.mem.alloc(16) + 8;
    let named = e.mem.alloc(16) + 8;
    e.mem.set_u32(named - 8, 5);
    e.mem.set_cstr(named, b"NodeA");
    e.mem.set_u32(EMPTY_FIXED_STRING, empty);
    e.register(REGISTER_NOTE, |_, _| 1u32.into_ret());
    e.register(BASE_LOAD_BINARY, |_, _| Ret::default());
    e.register(BASE_LINK_OBJECT, |_, _| Ret::default());
    e.register(BASE_IS_EQUAL, |_, _| 1u32.into_ret());
    e.register(BASE_COPY_MEMBERS, |_, _| Ret::default());
    e.register(MAP_SET_AT, |_, _| Ret::default());
    e.register(MAP_REMOVE_AT, |_, _| Ret::default());
    e.register(MAP_REMOVE_ALL, |_, _| Ret::default());
    e.register(FIXED_STRING_FROM, move |_, _| named.into_ret());
    e.register(STREAM_SAVE_C_STRING, |_, _| Ret::default());
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1].max(1)).into_ret());
    e.register(MEMORY_DEALLOCATE, |_, _| Ret::default());
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register(NI_FREE, |_, _| Ret::default());
    e.register(MEMSET, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1].to_le_bytes()[0]);
        }
        a[0].into_ret()
    });
    e.register(SPRINTF, |_, _| 0u32.into_ret());
    e.register(FAKE_SET_AV_OBJECT, |_, _| Ret::default());
    e.register(FAKE_SAVE_LINK, |_, _| Ret::default());
    (empty, named)
}

fn make_palette_with_item(e: &mut Engine, key: u32, obj: u32) -> (u32, u32) {
    let pal = e.mem.alloc(0x20);
    let buckets = e.mem.alloc(16);
    let item = e.mem.alloc(12);
    e.mem.set_u32(item + 4, key);
    e.mem.set_u32(item + 8, obj);
    let idx = key % 4;
    e.mem.set_u32(buckets + 4 * idx, item);
    e.mem.set_u32(pal + 0x0c, 4);
    e.mem.set_u32(pal + 0x10, buckets);
    e.mem.set_u32(pal + 0x14, 1);
    (pal, item)
}

#[test]
fn palette_map_helpers_and_recursion() {
    Diff::new(entry!(
        0x00a6_e540,
        default_av_object_palette::register_streamables(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[REGISTER_NOTE])
    .setup(|e, _| {
        setup_palette_world(e);
        vec![e.mem.alloc(0x1c), e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_e550,
        default_av_object_palette::map_set_item(Ptr, Ptr, Ptr, u32)
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let (empty, named) = setup_palette_world(e);
        let item = e.mem.alloc(12);
        e.mem.set_u32(item + 4, empty);
        let key_slot = e.mem.alloc(4);
        e.mem
            .set_u32(key_slot, if c.word(0) != 0 { named } else { empty });
        vec![0, item, key_slot, 0x1234]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_ef50,
        default_av_object_palette::map_new_item(Ptr) -> u32
    ))
    .family(&NIMAIN)
    .setup(|e, _| {
        setup_palette_world(e);
        vec![0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_f770,
        default_av_object_palette::map_get_next(Ptr, Ptr, Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let (empty, named) = setup_palette_world(e);
        let map = e.mem.alloc(16);
        let buckets = e.mem.alloc(16);
        let i0 = e.mem.alloc(12);
        let i1 = e.mem.alloc(12);
        e.mem.set_u32(i0 + 4, named);
        e.mem.set_u32(i0 + 8, 0x1111);
        e.mem.set_u32(i1 + 4, empty);
        e.mem.set_u32(i1 + 8, 0x2222);
        if c.word(0) == 0 {
            e.mem.set_u32(i0, i1);
        } else if c.word(0) == 1 {
            let b = (named % 4 + 1) % 4;
            if b > named % 4 {
                e.mem.set_u32(buckets + 4 * b, i1);
            }
        }
        e.mem.set_u32(map + 4, 4);
        e.mem.set_u32(map + 8, buckets);
        let pos = e.mem.alloc(4);
        e.mem.set_u32(pos, i0);
        let key = e.mem.alloc(4);
        e.mem.set_u32(key, empty);
        vec![map, pos, key, e.mem.alloc(4)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_eb20,
        default_av_object_palette::fixed_string_map_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[MAP_REMOVE_ALL, NI_FREE])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_palette_world(e);
        let map = e.mem.alloc(16);
        e.mem.set_u32(map + 8, e.mem.alloc(16));
        vec![map, c.word(0)]
    })
    .run()
    .assert_same();

    for (addr, func) in [
        (
            0x00a6_e870u32,
            entry!(
                0x00a6_e870,
                default_av_object_palette::recurse_and_add_objects(Ptr, Ptr)
            ),
        ),
        (
            0x00a6_e8e0u32,
            entry!(
                0x00a6_e8e0,
                default_av_object_palette::recurse_and_remove_objects(Ptr, Ptr)
            ),
        ),
    ] {
        let _ = addr;
        Diff::new(func)
            .family(&NIMAIN)
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                let (_empty, named) = setup_palette_world(e);
                let pvt = e.mem.alloc(0x98);
                e.mem.set_u32(pvt + 0x90, FAKE_SET_AV_OBJECT);
                let pal = e.mem.alloc(0x1c);
                e.mem.set_u32(pal, pvt);
                if c.word(0) == 0 {
                    return vec![0, pal];
                }
                let child = e.mem.alloc(0x10);
                e.mem.set_u32(child + 8, named);
                let cvt = e.mem.alloc(0x14);
                e.mem.set_u32(cvt + 0x0c, FAKE_IS_NODE);
                e.mem.set_u32(child, cvt);
                let root = e.mem.alloc(0xb0);
                e.mem.set_u32(root, cvt);
                e.mem.set_u32(root + 8, named);
                let arr = e.mem.alloc(4);
                e.mem.set_u32(arr, child);
                e.mem.set_u32(root + 0xa0, arr);
                e.mem.set_u16(root + 0xa6, 1);
                e.register(FAKE_IS_NODE, move |_, a| {
                    if a[0] == root { root } else { 0 }.into_ret()
                });
                vec![root, pal]
            })
            .run()
            .assert_same();
    }
}

#[test]
fn palette_clone_streaming_equality_and_viewer_strings() {
    Diff::new(entry!(
        0x00a6_ef70,
        default_av_object_palette::create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, NI_ALLOC, MEMSET, BASE_COPY_MEMBERS])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_palette_world(e);
        if c.word(0) == 0 {
            e.register(NI_NEW, |_, _| 0u32.into_ret());
        }
        vec![e.mem.alloc(0x1c), e.mem.alloc(0x20)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_e5b0,
        default_av_object_palette::process_clone(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .setup(|e, _| {
        let (_empty, named) = setup_palette_world(e);
        let pvt = e.mem.alloc(0x98);
        e.mem.set_u32(pvt + 0x90, FAKE_SET_AV_OBJECT);
        let clone = e.mem.alloc(0x1c);
        e.mem.set_u32(clone, pvt);
        let obj = e.mem.alloc(0x10);
        let scene = e.mem.alloc(0x10);
        let (pal, _) = make_palette_with_item(e, named, obj);
        e.mem.set_u32(pal + 0x18, scene);
        e.register(CLONE_MAP_GET_AT, move |e, a| {
            let out = if a[1] == pal {
                clone
            } else if a[1] == scene {
                0x7777_0001
            } else {
                0x7777_0002
            };
            e.mem.set_u32(a[2], out);
            1u32.into_ret()
        });
        let cloning = e.mem.alloc(0x20);
        e.mem.set_u32(cloning, e.mem.alloc(0x10));
        vec![pal, cloning]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_ea40,
        default_av_object_palette::load_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BASE_LOAD_BINARY, NI_FREE])
    .setup(|e, _| {
        let (_empty, named) = setup_palette_world(e);
        e.register(STREAM_RESOLVE_LINK_ID, |_, _| 0x5555_0001u32.into_ret());
        e.register(STREAM_LOAD_C_STRING, move |e, a| {
            e.mem.set_u32(a[1], named);
            Ret::default()
        });
        e.register(FAKE_READ, |e, a| {
            e.mem.set_u32(a[1], 1);
            a[2].into_ret()
        });
        let pvt = e.mem.alloc(0x98);
        e.mem.set_u32(pvt + 0x90, FAKE_SET_AV_OBJECT);
        let pal = e.mem.alloc(0x1c);
        e.mem.set_u32(pal, pvt);
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![pal, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_e6c0,
        default_av_object_palette::save_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BASE_LINK_OBJECT])
    .setup(|e, _| {
        let (_empty, named) = setup_palette_world(e);
        e.register(FAKE_WRITE, |_, a| a[2].into_ret());
        let (pal, _) = make_palette_with_item(e, named, 0x3333_4444);
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![pal, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_e7b0,
        default_av_object_palette::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BASE_IS_EQUAL])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let (_empty, named) = setup_palette_world(e);
        let found_val = u32::from(c.word(0) == 2);
        e.register(FAKE_GET_AV_OBJECT, move |_, _| found_val.into_ret());
        let (a, item) = make_palette_with_item(e, named, 0x1111);
        e.register(MAP_GET_FIRST_POS, move |_, _| item.into_ret());
        let pvt = e.mem.alloc(0x94);
        e.mem.set_u32(pvt + 0x8c, FAKE_GET_AV_OBJECT);
        let (b, _) = make_palette_with_item(e, named, 0x1111);
        e.mem.set_u32(b, pvt);
        if c.word(0) == 0 {
            e.mem.set_u32(b + 0x14, 2);
        }
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_eb60,
        default_av_object_palette::link_object(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        BASE_LINK_OBJECT,
        NI_ALLOC,
        MEMSET,
        MAP_SET_AT,
        MAP_REMOVE_ALL,
        NI_FREE,
    ])
    .setup(|e, _| {
        let (_empty, named) = setup_palette_world(e);
        let obj = e.mem.alloc(0x10);
        let new_name = e.mem.alloc(16);
        e.mem.set_cstr(new_name, b"NodeB");
        e.mem.set_u32(obj + 8, new_name);
        let (pal, _) = make_palette_with_item(e, named, obj);
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![pal, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_ed90,
        default_av_object_palette::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, ARRAY_SET_AT])
    .setup(|e, _| {
        let (_empty, named) = setup_palette_world(e);
        object_viewer_doubles(e);
        let rtti_name = e.mem.alloc(32);
        e.mem.set_cstr(rtti_name, b"NiDefaultAVObjectPalette");
        e.mem.set_u32(0x011f_4a04, rtti_name);
        let scene = e.mem.alloc(0x10);
        e.mem.set_u32(scene + 8, named);
        let (pal, _) = make_palette_with_item(e, named, scene);
        e.mem.set_u32(pal + 0x18, scene);
        let strings = make_viewer_strings(e, 2, 4);
        vec![pal, strings]
    })
    .run()
    .assert_same();
}
