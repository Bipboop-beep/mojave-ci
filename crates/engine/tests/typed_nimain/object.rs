//! Differential tests for `NiObject` (`00a5d2c0`..`00a5d6e0`).

use super::math_world::{
    object_viewer_doubles, object_world, stream_groups_all, stream_lifecycle_doubles,
    stream_tables, sync_doubles, STREAM_LIFECYCLE,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{
    layout::{NiObject, NiTPointerMap},
    object, NIMAIN,
};
use engine_typed::shader::layout::NiTArray;

const REF_OBJECT_COUNT: u32 = 0x011f_4400;
const NI_OBJECT_RTTI: u32 = 0x011f_4418;
const CLONE_MAP_GET_AT: u32 = 0x00a5_3c30;
const CLONE_MAP_SET_AT: u32 = 0x00b5_7ea0;
const CLONING_PROCESS_CONSTRUCT: u32 = 0x004a_d0c0;
/// `NiStream`'s vtable (`0109bdcc`, the page `object_world` maps) and the stand-ins of its `Load`
/// and `Save`; `NiMemStream`'s constructors, destructor and buffer handover (the crt family's).
const NI_STREAM_VTABLE: u32 = 0x0109_bdcc;
const FAKE_STREAM_LOAD: u32 = 0x00ff_2f20;
const FAKE_STREAM_SAVE: u32 = 0x00ff_2f24;
const MEM_STREAM_CONSTRUCT: u32 = 0x00aa_2fb0;
const MEM_STREAM_CONSTRUCT_EMPTY: u32 = 0x00aa_2ff0;
const MEM_STREAM_DESTRUCT: u32 = 0x00aa_2d30;
const MEM_STREAM_TAKE_BUFFER: u32 = 0x00aa_2d60;
const NI_FREE: u32 = 0x00aa_10f0;
const SIZED_DELETE: u32 = 0x00aa_1460;
const NI_ALLOC: u32 = 0x00aa_1070;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

const FAKE_DELETE_THIS: u32 = 0x00ff_2900;
const FAKE_GET_RTTI: u32 = 0x00ff_2904;
const FAKE_CREATE_CLONE: u32 = 0x00ff_2908;
const FAKE_PROCESS_CLONE: u32 = 0x00ff_290c;
const FAKE_SET_GROUP: u32 = 0x00ff_2910;
const FAKE_STREAM_REG: u32 = 0x00ff_2914;
const FAKE_MAP_HASH: u32 = 0x00ff_2918;
const FAKE_MAP_EQ: u32 = 0x00ff_291c;
const FAKE_MAP_SET_VAL: u32 = 0x00ff_2920;
const FAKE_MAP_NEW_ITEM: u32 = 0x00ff_2924;
const FAKE_MAP_DTOR: u32 = 0x00ff_2928;
const FAKE_READ: u32 = 0x00ff_292c;

fn make_object_vtable(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(0x90);
    e.mem.set_u32(vt + 0x04, FAKE_DELETE_THIS);
    e.mem.set_u32(vt + 0x08, FAKE_GET_RTTI);
    e.mem.set_u32(vt + 0x48, FAKE_CREATE_CLONE);
    e.mem.set_u32(vt + 0x68, FAKE_PROCESS_CLONE);
    e.mem.set_u32(vt + 0x84, FAKE_SET_GROUP);
    e.register(FAKE_DELETE_THIS, |_, _| Ret::default());
    e.register(FAKE_CREATE_CLONE, |_, a| (a[0] ^ 0x1111).into_ret());
    e.register(FAKE_PROCESS_CLONE, |_, _| Ret::default());
    e.register(FAKE_SET_GROUP, |_, _| Ret::default());
    vt
}

#[test]
fn object_construct_and_destruct() {
    Diff::new(entry!(
        0x00a5_d3a0,
        object::construct(Ptr<NiObject>) -> Ptr<NiObject>
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 5])])
    .setup(|e, c| {
        sync_doubles(e);
        e.map(0x011f_4000, 0x1000);
        e.mem.set_u32(REF_OBJECT_COUNT, c.word(0));
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this + 4, 99);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a5_d3d0, object::destruct(Ptr<NiObject>)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[1, 10])])
        .setup(|e, c| {
            sync_doubles(e);
            e.map(0x011f_4000, 0x1000);
            e.mem.set_u32(REF_OBJECT_COUNT, c.word(0));
            let this = e.mem.alloc(0x10);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn object_clone_and_stream_forwarding() {
    Diff::new(entry!(
        0x00a5_d2c0,
        object::clone_with_process(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, _| {
        let vt = make_object_vtable(e);
        let this = e.mem.alloc(8);
        e.mem.set_u32(this, vt);
        let cloning = e.mem.alloc(0x10);
        vec![this, cloning]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_d2f0,
        object::register_streamables(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let vt = e.mem.alloc(0x30);
        e.mem.set_u32(vt + 0x24, FAKE_STREAM_REG);
        let ret = c.word(0);
        e.register_double(FAKE_STREAM_REG, move |_, _| ret.into_ret());
        let this = e.mem.alloc(8);
        let stream = e.mem.alloc(8);
        e.mem.set_u32(stream, vt);
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_d310,
        object::get_streamable_rtti(Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0x1234_0000, 0])])
    .setup(|e, c| {
        let vt = make_object_vtable(e);
        let rtti = c.word(0);
        e.register_double(FAKE_GET_RTTI, move |_, _| rtti.into_ret());
        let this = e.mem.alloc(8);
        e.mem.set_u32(this, vt);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn object_pointer_map_set_at() {
    Diff::new(entry!(
        0x00a5_d320,
        object::pointer_map_set_at(Ptr<NiTPointerMap>, u32, u32)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[10, 20, 30]), Input::Of(&[0, 1, 0x102])])
    .setup(|e, c| {
        let vt = e.mem.alloc(0x20);
        e.mem.set_u32(vt + 0x04, FAKE_MAP_HASH);
        e.mem.set_u32(vt + 0x08, FAKE_MAP_EQ);
        e.mem.set_u32(vt + 0x0c, FAKE_MAP_SET_VAL);
        e.mem.set_u32(vt + 0x14, FAKE_MAP_NEW_ITEM);
        e.register(FAKE_MAP_HASH, |_, a| (a[1] % 4).into_ret());
        e.register(FAKE_MAP_EQ, |_, a| u32::from(a[1] == a[2]).into_ret());
        e.register(FAKE_MAP_NEW_ITEM, |e, _| e.mem.alloc(0xc).into_ret());
        e.register(FAKE_MAP_SET_VAL, |e, a| {
            e.mem.set_u32(a[1] + 4, a[2]);
            e.mem.set_u8(a[1] + 8, a[3].to_le_bytes()[0]);
            Ret::default()
        });
        let map = e.mem.alloc(0x10);
        let table = e.mem.alloc(0x10);
        e.mem.set_u32(map, vt);
        e.mem.set_u32(map + 4, 4);
        e.mem.set_u32(map + 8, table);
        // Seed bucket 2 with two colliding keys: 10 -> 20 (both % 4 == 2)
        let i1 = e.mem.alloc(0xc);
        let i2 = e.mem.alloc(0xc);
        e.mem.set_u32(i1, i2);
        e.mem.set_u32(i1 + 4, 10);
        e.mem.set_u8(i1 + 8, 0);
        e.mem.set_u32(i2, 0);
        e.mem.set_u32(i2 + 4, 20);
        e.mem.set_u8(i2 + 8, 1);
        e.mem.set_u32(table + 8, i1);
        e.mem.set_u32(map + 0xc, 2);
        vec![map, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn object_clone_helpers_and_copy_members() {
    Diff::new(entry!(
        0x00a5_d3f0,
        object::find_or_create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let vt = make_object_vtable(e);
        let found = c.word(0);
        e.register_double(CLONE_MAP_GET_AT, move |e, a| {
            if found != 0 {
                e.mem.set_u32(a[2], 0x7777_0000);
            }
            found.into_ret()
        });
        let this = e.mem.alloc(8);
        e.mem.set_u32(this, vt);
        let cloning = e.mem.alloc(0x10);
        e.mem.set_u32(cloning, 0x5555_0000);
        vec![this, cloning]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a5_d430, object::process_clone(Ptr, Ptr)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, _| {
            let map_vt = e.mem.alloc(0x20);
            e.mem.set_u32(map_vt + 0x04, FAKE_MAP_HASH);
            e.mem.set_u32(map_vt + 0x08, FAKE_MAP_EQ);
            e.mem.set_u32(map_vt + 0x0c, FAKE_MAP_SET_VAL);
            e.mem.set_u32(map_vt + 0x14, FAKE_MAP_NEW_ITEM);
            e.register(FAKE_MAP_HASH, |_, _| 0u32.into_ret());
            e.register(FAKE_MAP_EQ, |_, a| u32::from(a[1] == a[2]).into_ret());
            e.register(FAKE_MAP_NEW_ITEM, |e, _| e.mem.alloc(0xc).into_ret());
            e.register(FAKE_MAP_SET_VAL, |_, _| Ret::default());
            let map = e.mem.alloc(0x10);
            let table = e.mem.alloc(0x10);
            e.mem.set_u32(map, map_vt);
            e.mem.set_u32(map + 4, 4);
            e.mem.set_u32(map + 8, table);
            let this = e.mem.alloc(8);
            let cloning = e.mem.alloc(0x10);
            e.mem.set_u32(cloning + 4, map);
            vec![this, cloning]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a5_d450, object::copy_members(Ptr, Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[CLONE_MAP_SET_AT])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, _| {
            e.register(CLONE_MAP_SET_AT, |_, _| Ret::default());
            let this = e.mem.alloc(8);
            let clone = e.mem.alloc(8);
            let cloning = e.mem.alloc(0x10);
            e.mem.set_u32(cloning, 0x6666_0000);
            vec![this, clone, cloning]
        })
        .run()
        .assert_same();
}

#[test]
fn object_create_deep_copy_load_clone_default() {
    Diff::new(entry!(0x00a5_d510, object::create_deep_copy(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(STREAM_LIFECYCLE)
        .goes_by_address(&[
            MEM_STREAM_CONSTRUCT,
            MEM_STREAM_CONSTRUCT_EMPTY,
            MEM_STREAM_DESTRUCT,
            MEM_STREAM_TAKE_BUFFER,
        ])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            object_world(e);
            let vt = make_object_vtable(e);
            let obj_a = e.mem.alloc(8);
            let obj_b = e.mem.alloc(8);
            e.mem.set_u32(obj_a, vt);
            e.mem.set_u32(obj_a + 4, 2);
            e.mem.set_u32(obj_b, vt);
            e.mem.set_u32(obj_b + 4, 1);
            let top = e.mem.alloc(4);
            let (new_obj, old_obj) = match c.word(0) {
                0 => (0, 0),
                1 => (obj_a, 0),
                2 => (obj_a, obj_b),
                3 => (obj_a, obj_a),
                _ => (0, obj_b),
            };
            e.mem.set_u32(top, new_obj);
            // `NiStream`'s constructor, `InsertObject`, `Save` and `Load` to and from a buffer and
            // destructor are the family's and run on the stack's stream. Its virtual `Save` (+0x10)
            // and `Load` (+4) stand in: the save ends its memory stream at 0x40 bytes, whose buffer
            // is 0x88880000; the load leaves `top` the stream's top-level objects.
            stream_lifecycle_doubles(e);
            e.mem.set_u32(NI_STREAM_VTABLE + 4, FAKE_STREAM_LOAD);
            e.mem.set_u32(NI_STREAM_VTABLE + 0x10, FAKE_STREAM_SAVE);
            e.register(FAKE_STREAM_SAVE, |e, a| {
                e.mem.set_u32(a[1] + 0x18, 0x40);
                1u32.into_ret()
            });
            e.register_double(FAKE_STREAM_LOAD, move |e, a| {
                e.mem.set_u32(a[0] + 0x220, top);
                1u32.into_ret()
            });
            for addr in [MEM_STREAM_CONSTRUCT, MEM_STREAM_CONSTRUCT_EMPTY] {
                e.register(addr, |_, a| a[0].into_ret());
            }
            e.register(MEM_STREAM_DESTRUCT, |_, _| Ret::default());
            e.register(MEM_STREAM_TAKE_BUFFER, |_, _| 0x8888_0000u32.into_ret());
            e.register(NI_FREE, |_, _| Ret::default());
            // `InsertObject` counts the object while it appends it: it is a counted object.
            let this = e.mem.alloc(8);
            e.mem.set_u32(this, vt);
            e.mem.set_u32(this + 4, 1);
            let result = e.mem.alloc(4);
            e.mem.set_u32(result, old_obj);
            vec![this, result]
        })
        .goes_by_address(&[0x00a6_44a0])
        .run()
        .assert_same();

    Diff::new(entry!(0x00a5_d610, object::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[
            0x0500_0005,
            0x0500_0006,
            0x0a01_0071,
            0x0a01_0072,
        ])])
        .setup(|e, c| {
            let vt = make_object_vtable(e);
            e.register(FAKE_READ, |e, a| {
                e.mem.set_u32(a[1], 0x42);
                a[2].into_ret()
            });
            let this = e.mem.alloc(8);
            e.mem.set_u32(this, vt);
            // `GetGroupFromID` (the family's) answers group `id + 0x100` from the stream's table.
            let stream = e.mem.alloc(0x5c4);
            stream_tables(e, stream);
            stream_groups_all(e, stream, |id| id + 0x100);
            let input = e.mem.alloc(0x10);
            e.mem.set_u32(input + 4, 12);
            e.mem.set_u32(input + 8, FAKE_READ);
            e.mem.set_u32(stream + 0xd8, c.word(0));
            e.mem.set_u32(stream + 0x24c, input);
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a5_d680, object::clone_default(Ptr) -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[CLONING_PROCESS_CONSTRUCT])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let vt = make_object_vtable(e);
            let map_vt = e.mem.alloc(8);
            e.mem.set_u32(map_vt, FAKE_MAP_DTOR);
            e.register(FAKE_MAP_DTOR, |_, _| Ret::default());
            let m0 = e.mem.alloc(8);
            let m1 = e.mem.alloc(8);
            e.mem.set_u32(m0, map_vt);
            e.mem.set_u32(m1, map_vt);
            let mask = c.word(0);
            e.register_double(CLONING_PROCESS_CONSTRUCT, move |e, a| {
                e.mem.set_u32(a[0], if mask & 1 != 0 { m0 } else { 0 });
                e.mem.set_u32(a[0] + 4, if mask & 2 != 0 { m1 } else { 0 });
                a[0].into_ret()
            });
            let this = e.mem.alloc(8);
            e.mem.set_u32(this, vt);
            vec![this]
        })
        .run()
        .assert_same();
}

#[test]
fn object_is_equal_deleting_dtor_and_viewer_strings() {
    Diff::new(entry!(0x00a5_d470, object::is_equal(Ptr, Ptr) -> bool))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            let s1 = e.mem.alloc(0x10);
            e.mem.write(s1, b"NiObject\0");
            let s2 = e.mem.alloc(0x10);
            e.mem.write(s2, b"NiObject\0");
            let s3 = e.mem.alloc(0x10);
            e.mem.write(s3, b"NiObjectNET\0");
            let r1 = e.mem.alloc(8);
            let r2 = e.mem.alloc(8);
            let r3 = e.mem.alloc(8);
            e.mem.set_u32(r1, s1);
            e.mem.set_u32(r2, s2);
            e.mem.set_u32(r3, s3);
            let vt = make_object_vtable(e);
            let this = e.mem.alloc(8);
            let other = e.mem.alloc(8);
            e.mem.set_u32(this, vt);
            e.mem.set_u32(other, vt);
            let mode = c.word(0);
            e.register_double(FAKE_GET_RTTI, move |_, a| {
                if a[0] == this {
                    r1.into_ret()
                } else if mode == 1 {
                    r2.into_ret()
                } else {
                    r3.into_ret()
                }
            });
            let arg_other = if mode == 0 { 0 } else { other };
            vec![this, arg_other]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a5_d4e0,
        object::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        sync_doubles(e);
        e.map(0x011f_4000, 0x1000);
        e.mem.set_u32(REF_OBJECT_COUNT, 7);
        e.register(SIZED_DELETE, |_, _| Ret::default());
        let this = e.mem.alloc(8);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_d6e0,
        object::get_viewer_strings(Ptr, Ptr<NiTArray>)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[STRINGS_SET_AT, NI_ALLOC])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        e.map(0x011f_4000, 0x1000);
        e.mem.set_u32(NI_OBJECT_RTTI, 0x5151_0000);
        object_viewer_doubles(e);
        let this = e.mem.alloc(8);
        e.mem.set_u32(this + 4, 3);
        let strings = e.mem.alloc(0x10);
        e.mem
            .set_u16(strings + 8, if c.word(0) == 0 { 1 } else { 8 });
        e.mem.set_u16(strings + 0xa, 0);
        e.mem.set_u16(strings + 0xe, 2);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
