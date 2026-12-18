//! Differential tests for `NiSkinInstance` (`gamebryo-033`, 11 functions).

use super::math_world::{
    make_rtti, make_stream, make_viewer_strings, object_viewer_doubles, object_world,
    register_stream_doubles,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::nimain::{skin_instance, NIMAIN};

const NI_SKIN_INSTANCE_RTTI: u32 = 0x011f_5b2c;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NOTHING_STUB: u32 = 0x00a8_9af0;
const POINTER_ASSIGN: u32 = 0x0066_b0d0;
const INT_MAP_SET_AT: u32 = 0x00b5_7ea0;
const CLONE_MAP_GET_AT: u32 = 0x00a5_3c30;
const QSORT: u32 = 0x00ec_6f20;
const SPRINTF: u32 = 0x00ec_623a;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

const FAKE_READ: u32 = 0x00ff_64c0;
const FAKE_WRITE: u32 = 0x00ff_64c4;
const FAKE_SAVE_LINK: u32 = 0x00ff_64c8;
const FAKE_GET_RTTI: u32 = 0x00ff_64cc;
const FAKE_REG_STREAM: u32 = 0x00ff_64d0;
const FAKE_CHILD_REG: u32 = 0x00ff_64d4;
const FAKE_CHILD_EQ: u32 = 0x00ff_64d8;
const FAKE_DELETE_THIS: u32 = 0x00ff_64dc;
const FAKE_PART_VIEWER: u32 = 0x00ff_64e0;

fn setup_skin_instance_world(e: &mut Engine) {
    object_world(e);
    register_stream_doubles(e);
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register(NI_FREE, |_, _| Ret::default());
    e.register(NOTHING_STUB, |_, _| Ret::default());
    e.register(POINTER_ASSIGN, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        a[0].into_ret()
    });
    e.register(INT_MAP_SET_AT, |_, _| Ret::default());
    e.register(QSORT, |_, _| Ret::default());
    e.register(FAKE_DELETE_THIS, |_, _| Ret::default());
    e.register(FAKE_READ, |e, a| {
        e.mem.set_u32(a[1], 0);
        a[2].into_ret()
    });
    e.register(FAKE_PART_VIEWER, |_, _| Ret::default());
}

#[test]
fn skin_instance_factory_streaming_link_and_post_link() {
    Diff::new(entry!(
        0x00a8_66f0,
        skin_instance::create_object() -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_skin_instance_world(e);
        if c.word(0) == 0 {
            e.register(NI_NEW, |_, _| 0u32.into_ret());
        }
        vec![]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a8_6340, skin_instance::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .inputs(&[Input::Of(&[0x0a01_0064, 0x0a01_0065])])
        .setup(|e, c| {
            setup_skin_instance_world(e);
            let stream = make_stream(e, c.word(0), FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![
                super::math_world::stream_object(e, 0x34, b"NiSkinInstance"),
                stream,
            ]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a8_6380, skin_instance::link_object(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NOTHING_STUB, NI_ALLOC])
        .inputs(&[Input::Of(&[0x0a01_0064, 0x0a01_0065])])
        .setup(|e, c| {
            setup_skin_instance_world(e);
            let obj = e.mem.alloc(0x10);
            e.register_double(0x00a6_3430, move |_, _| obj.into_ret());
            e.register(0x00a6_3460, |_, _| 2u32.into_ret());
            let stream = make_stream(e, c.word(0), FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![e.mem.alloc(0x34), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a8_6740,
        skin_instance::post_link_object(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[POINTER_ASSIGN])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_skin_instance_world(e);
        let version = if c.word(0) == 0 {
            0x0a01_0065
        } else {
            0x0a01_0064
        };
        let stream = make_stream(e, version, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        let this = e.mem.alloc(0x34);
        if c.word(0) == 2 {
            let pvt = e.mem.alloc(8);
            e.mem.set_u32(pvt + 4, FAKE_DELETE_THIS);
            let part = e.mem.alloc(0x10);
            e.mem.set_u32(part, pvt);
            e.mem.set_u32(part + 4, 1);
            let data = e.mem.alloc(0x48);
            e.mem.set_u32(data + 8, part);
            e.mem.set_u32(this + 8, data);
        }
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a8_67a0, skin_instance::save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NOTHING_STUB])
        .setup(|e, _| {
            setup_skin_instance_world(e);
            e.register(FAKE_WRITE, |_, a| a[2].into_ret());
            e.register(FAKE_SAVE_LINK, |_, _| Ret::default());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            let data = e.mem.alloc(0x48);
            e.mem.set_u32(data + 0x44, 2);
            let bones = e.mem.alloc(8);
            e.mem.set_u32(bones, 0x1111);
            e.mem.set_u32(bones + 4, 0x2222);
            let this = e.mem.alloc(0x34);
            e.mem.set_u32(this + 8, data);
            e.mem.set_u32(this + 0x14, bones);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn skin_instance_register_equality_cloning_and_viewer_strings() {
    Diff::new(entry!(
        0x00a8_6460,
        skin_instance::register_streamables(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let ok = u32::from(c.word(0) != 0);
        e.register_double(FAKE_REG_STREAM, move |_, _| ok.into_ret());
        e.register(FAKE_CHILD_REG, |_, _| 1u32.into_ret());
        let svt = e.mem.alloc(0x30);
        e.mem.set_u32(svt + 0x24, FAKE_REG_STREAM);
        let stream = e.mem.alloc(0x10);
        e.mem.set_u32(stream, svt);
        let cvt = e.mem.alloc(0x60);
        e.mem.set_u32(cvt + 0x54, FAKE_CHILD_REG);
        let data = e.mem.alloc(0x48);
        e.mem.set_u32(data, cvt);
        e.mem.set_u32(data + 0x44, 1);
        let part = e.mem.alloc(0x10);
        e.mem.set_u32(part, cvt);
        let root = e.mem.alloc(0x10);
        e.mem.set_u32(root, cvt);
        let bone = e.mem.alloc(0x10);
        e.mem.set_u32(bone, cvt);
        let bones = e.mem.alloc(4);
        e.mem.set_u32(bones, bone);
        let this = e.mem.alloc(0x34);
        e.mem.set_u32(this + 8, data);
        if c.word(0) == 2 {
            e.mem.set_u32(this + 0x0c, part);
        }
        e.mem.set_u32(this + 0x10, root);
        e.mem.set_u32(this + 0x14, bones);
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_64d0,
        skin_instance::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_skin_instance_world(e);
        let rtti = make_rtti(e, b"NiSkinInstance", 0);
        e.register_double(FAKE_GET_RTTI, move |_, _| rtti.into_ret());
        let eq = u32::from(c.word(0) != 1);
        e.register_double(FAKE_CHILD_EQ, move |_, _| eq.into_ret());
        let vt = e.mem.alloc(0x64);
        e.mem.set_u32(vt + 8, FAKE_GET_RTTI);
        e.mem.set_u32(vt + 0x5c, FAKE_CHILD_EQ);
        let obj = e.mem.alloc(0x10);
        e.mem.set_u32(obj, vt);
        let a = e.mem.alloc(0x34);
        let b = e.mem.alloc(0x34);
        e.mem.set_u32(a, vt);
        e.mem.set_u32(b, vt);
        e.mem.set_u32(a + 8, obj);
        e.mem.set_u32(b + 8, obj);
        if c.word(0) == 2 {
            e.mem.set_u32(a + 0x0c, obj);
            e.mem.set_u32(b + 0x0c, obj);
        } else if c.word(0) == 3 {
            e.mem.set_u32(b + 0x0c, obj);
        }
        vec![a, if c.word(0) == 0 { 0 } else { b }]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_62d0,
        skin_instance::any_bone_cloned(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .goes_by_address(&[0x00a5_3c30])
    .setup(|e, c| {
        let mode = c.word(0);
        e.register_double(CLONE_MAP_GET_AT, move |_, a| {
            let hit = (mode == 1 && a[1] == 0x2000) || (mode == 2 && a[1] == 0x3002);
            u32::from(hit).into_ret()
        });
        let data = e.mem.alloc(0x48);
        e.mem.set_u32(data + 0x44, 2);
        let bones = e.mem.alloc(8);
        e.mem.set_u32(bones, 0x3001);
        e.mem.set_u32(bones + 4, 0x3002);
        let this = e.mem.alloc(0x34);
        e.mem.set_u32(this + 8, data);
        e.mem.set_u32(this + 0x10, 0x2000);
        e.mem.set_u32(this + 0x14, bones);
        let cloning = e.mem.alloc(0x10);
        vec![this, cloning]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_6660,
        skin_instance::copy_members(Ptr, Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[INT_MAP_SET_AT])
    .setup(|e, _| {
        setup_skin_instance_world(e);
        let pvt = e.mem.alloc(8);
        e.mem.set_u32(pvt + 4, FAKE_DELETE_THIS);
        let old = e.mem.alloc(0x10);
        e.mem.set_u32(old, pvt);
        e.mem.set_u32(old + 4, 1);
        let data = e.mem.alloc(0x10);
        e.mem.set_u32(data + 4, 1);
        let this = e.mem.alloc(0x34);
        e.mem.set_u32(this + 8, data);
        let clone = e.mem.alloc(0x34);
        e.mem.set_u32(clone + 8, old);
        let cloning = e.mem.alloc(0x10);
        let block = e.mem.alloc(0x10);
        e.mem.set_u32(cloning, block);
        vec![this, clone, cloning]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_6830,
        skin_instance::create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, NI_ALLOC, INT_MAP_SET_AT])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_skin_instance_world(e);
        let do_clone = c.word(0) != 0;
        e.register_double(CLONE_MAP_GET_AT, move |e, a| {
            if do_clone && a[1] == 0x2000 {
                e.mem.set_u32(a[2], 0x9000);
                1u32.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        let data = e.mem.alloc(0x48);
        e.mem.set_u32(data + 4, 1);
        e.mem.set_u32(data + 0x44, 1);
        let bones = e.mem.alloc(4);
        e.mem.set_u32(bones, 0x3001);
        let this = e.mem.alloc(0x34);
        e.mem.set_u32(this + 8, data);
        e.mem.set_u32(this + 0x10, 0x2000);
        e.mem.set_u32(this + 0x14, bones);
        let cloning = e.mem.alloc(0x10);
        let block = e.mem.alloc(0x10);
        e.mem.set_u32(cloning, block);
        vec![this, cloning]
    })
    .goes_by_address(&[0x00a5_3c30])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_6920,
        skin_instance::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, NI_FREE, QSORT, STRINGS_SET_AT])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_skin_instance_world(e);
        object_viewer_doubles(e);
        let cls_name = e.mem.alloc(24);
        e.mem.write(cls_name, b"NiSkinInstance\0");
        e.mem.set_u32(NI_SKIN_INSTANCE_RTTI, cls_name);
        e.register(SPRINTF, |e, a| {
            e.mem.write(a[0], b"Bone0 (00001000)\0");
            16u32.into_ret()
        });
        let this = e.mem.alloc(0x34);
        let root_name = e.mem.alloc(16);
        e.mem.write(root_name, b"RootBone\0");
        let root = e.mem.alloc(0x10);
        e.mem.set_u32(root + 8, root_name);
        e.mem.set_u32(this + 0x10, root);
        if c.word(0) != 0 {
            let pvt = e.mem.alloc(0x64);
            e.mem.set_u32(pvt + 0x60, FAKE_PART_VIEWER);
            let part = e.mem.alloc(0x10);
            e.mem.set_u32(part, pvt);
            e.mem.set_u32(part + 8, 2);
            let data = e.mem.alloc(0x48);
            e.mem.set_u32(data + 0x44, 1);
            let bone_name = e.mem.alloc(16);
            e.mem.write(bone_name, b"Pelvis\0");
            let bone = e.mem.alloc(0x10);
            e.mem.set_u32(bone + 8, bone_name);
            let bones = e.mem.alloc(4);
            e.mem.set_u32(bones, bone);
            e.mem.set_u32(this + 8, data);
            e.mem.set_u32(this + 0x0c, part);
            e.mem.set_u32(this + 0x14, bones);
        }
        let strings = make_viewer_strings(e, 12, 4);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
