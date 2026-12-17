//! Differential tests for `NiAVObject` (`00a59e50`..`00a5b230`) and `NiTMapBase::GetAt` (`00b63170`).

use super::math_world::{
    all_viewer_doubles, build_pointer_list, make_pointer_map, make_rtti, make_stream,
    make_viewer_strings, object_world, register_stream_doubles, FAKE_STREAM_REG_OBJ,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::culling::layout::NiAVObject;
use engine_typed::nimain::layout::{NiTPointerList, NiTPointerMap};
use engine_typed::nimain::{av_object, NIMAIN};
use engine_typed::scene::SCENE;
use engine_typed::shader::layout::NiTArray;

const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const GET_PROPERTY: u32 = 0x00a5_9d30;
const LIST_ADD_TAIL: u32 = 0x00a5_a310;
const LIST_ADD_HEAD: u32 = 0x0043_9fd0;
const LIST_REMOVE: u32 = 0x0057_c5d0;
const POINTER_ASSIGN: u32 = 0x0066_b0d0;
const NI_POINTER_ASSIGN: u32 = 0x006e_5cc0;
const AV_OBJECT_DROP: u32 = 0x00a5_a390;
const POINT_DIFFERS: u32 = 0x0043_9090;
const MATRIX_EQ: u32 = 0x004d_9ae0;
const STREAM_GET_OBJECT: u32 = 0x00a6_3430;
const STREAM_GET_COUNT: u32 = 0x00a6_3460;
const CREATE_OBJECT_BY_NAME: u32 = 0x00a6_34b0;
const STREAM_GET_GROUP: u32 = 0x00a6_34e0;
const CLONE_MAP_LOOKUP: u32 = 0x00a5_3c30;
const BOUND_VIEWER_STRING: u32 = 0x00a7_fb20;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

const FAKE_RENDER_PURGE: u32 = 0x00ff_2308;
const FAKE_PROC_CLONE: u32 = 0x00ff_230c;
const FAKE_REG_STREAM: u32 = 0x00ff_2310;
const FAKE_PROP_TYPE: u32 = 0x00ff_2314;
const FAKE_PROP_TYPE_OTHER: u32 = 0x00ff_2318;
const FAKE_IS_EQUAL: u32 = 0x00ff_231c;
const FAKE_RTTI_A: u32 = 0x00ff_2320;
const FAKE_RTTI_B: u32 = 0x00ff_2324;
const FAKE_READ: u32 = 0x00ff_2328;
const FAKE_WRITE: u32 = 0x00ff_232c;
const FAKE_SAVE_LINK: u32 = 0x00ff_2330;
const FAKE_COLL_INIT: u32 = 0x00ff_2334;
const FAKE_COLL_CONVERT: u32 = 0x00ff_2338;
const FAKE_DELETE: u32 = 0x00ff_233c;
const FAKE_SET_GROUP: u32 = 0x00ff_2340;

fn make_map(e: &mut Engine, entries: &[(u32, u8)]) -> u32 {
    make_pointer_map(e, entries)
}

#[test]
fn av_object_map_purge_cloning_and_streamables() {
    Diff::new(entry!(
        0x00b6_3170,
        av_object::pointer_map_get_at(Ptr<NiTPointerMap>, u32, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0x1000, 0x1004, 0x1008, 0x1001])])
    .setup(|e, c| {
        let map = make_map(e, &[(0x1000, 1), (0x1004, 0)]);
        let out = e.mem.alloc(4);
        e.mem.set_u32(out, 0xaaaa_aaaa);
        vec![map, c.word(0), out]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_9e50,
        av_object::purge_renderer_data(Ptr<NiAVObject>, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[GET_PROPERTY])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 0x5555])])
    .setup(|e, c| {
        let prop = c.word(0);
        e.register_double(GET_PROPERTY, move |_, _| prop.into_ret());
        e.register(FAKE_RENDER_PURGE, |_, _| Ret::default());
        let rvt = e.mem.alloc(0x100);
        e.mem.set_u32(rvt + 0xf4, FAKE_RENDER_PURGE);
        let renderer = e.mem.alloc(0x10);
        e.mem.set_u32(renderer, rvt);
        vec![e.mem.alloc(0x9c), renderer]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_9e70,
        av_object::process_property_clones(Ptr<NiAVObject>, Ptr<NiTPointerList>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        e.register(FAKE_PROC_CLONE, |_, _| Ret::default());
        let pvt = e.mem.alloc(0x80);
        e.mem.set_u32(pvt + 0x68, FAKE_PROC_CLONE);
        let p1 = e.mem.alloc(0x10);
        let p2 = e.mem.alloc(0x10);
        e.mem.set_u32(p1, pvt);
        e.mem.set_u32(p2, pvt);
        let map = make_map(e, &[(p1, 1)]);
        let cloning = e.mem.alloc(0x10);
        e.mem.set_u32(cloning + 4, map);
        let list = e.mem.alloc(0xc);
        if c.word(0) != 0 {
            build_pointer_list(e, list, &[p1, p2]);
        }
        vec![e.mem.alloc(0x9c), list, cloning]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_9ec0,
        av_object::process_clone(Ptr<NiAVObject>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        e.register(CLONE_MAP_LOOKUP, |_, _| 1u32.into_ret());
        e.register(FAKE_PROC_CLONE, |_, _| Ret::default());
        let vt = e.mem.alloc(0x80);
        e.mem.set_u32(vt + 0x68, FAKE_PROC_CLONE);
        let p1 = e.mem.alloc(0x10);
        let coll = e.mem.alloc(0x10);
        e.mem.set_u32(p1, vt);
        e.mem.set_u32(coll, vt);
        let map = make_map(e, &[]);
        let cloning = e.mem.alloc(0x10);
        e.mem.set_u32(cloning, 0x7000);
        e.mem.set_u32(cloning + 4, map);
        let this = e.mem.alloc(0x9c);
        if c.word(0) != 0 {
            build_pointer_list(e, this + 0x24, &[p1]);
            e.mem.set_u32(this + 0x1c, coll);
        }
        vec![this, cloning]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_9f00,
        av_object::register_streamables(Ptr<NiAVObject>, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        object_world(e);
        let base_ok = u32::from(c.word(0) != 0);
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        e.register_double(FAKE_STREAM_REG_OBJ, move |_, _| base_ok.into_ret());
        e.register(FAKE_REG_STREAM, |_, _| 1u32.into_ret());
        let vt = e.mem.alloc(0x60);
        e.mem.set_u32(vt + 0x54, FAKE_REG_STREAM);
        let p1 = e.mem.alloc(0x10);
        let coll = e.mem.alloc(0x10);
        e.mem.set_u32(p1, vt);
        e.mem.set_u32(coll, vt);
        let this = e.mem.alloc(0x9c);
        if c.word(0) == 2 {
            build_pointer_list(e, this + 0x24, &[0, p1]);
            e.mem.set_u32(this + 0x1c, coll);
        }
        vec![this, stream]
    })
    .run()
    .assert_same();
}

#[test]
fn av_object_properties_equality_and_destructor() {
    Diff::new(entry!(
        0x00a5_9f50,
        av_object::property_state_set_property(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[POINTER_ASSIGN])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        e.register(POINTER_ASSIGN, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        let kind = if c.word(0) == 1 { 8u32 } else { 3u32 };
        e.register_double(FAKE_PROP_TYPE, move |_, _| kind.into_ret());
        let vt = e.mem.alloc(0xa0);
        e.mem.set_u32(vt + 0x8c, FAKE_PROP_TYPE);
        let prop = if c.word(0) == 0 {
            0
        } else {
            let p = e.mem.alloc(0x10);
            e.mem.set_u32(p, vt);
            p
        };
        vec![e.mem.alloc(0x28), prop]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_a260,
        av_object::is_equal(Ptr<NiAVObject>, Ptr<NiAVObject>) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_FREE, MATRIX_EQ, POINT_DIFFERS])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10])])
    .setup(|e, c| {
        object_world(e);
        let mode = c.word(0);
        let rtti_a = make_rtti(e, b"NiAVObject", 0);
        let rtti_b = make_rtti(e, b"Other", 0);
        e.register_double(FAKE_RTTI_A, move |_, _| rtti_a.into_ret());
        e.register_double(FAKE_RTTI_B, move |_, _| rtti_b.into_ret());
        let mat_eq = u32::from(mode != 2);
        e.register_double(MATRIX_EQ, move |_, _| mat_eq.into_ret());
        e.register(POINT_DIFFERS, |_, _| 0u32.into_ret());
        let sub_eq = u32::from(mode != 6 && mode != 9);
        e.register_double(FAKE_IS_EQUAL, move |_, _| sub_eq.into_ret());
        let vt_a = e.mem.alloc(0x80);
        let vt_b = e.mem.alloc(0x80);
        e.mem.set_u32(vt_a + 8, FAKE_RTTI_A);
        e.mem.set_u32(vt_a + 0x5c, FAKE_IS_EQUAL);
        e.mem.set_u32(vt_b + 8, FAKE_RTTI_B);
        let this = e.mem.alloc(0x9c);
        let other = e.mem.alloc(0x9c);
        e.mem.set_u32(this, vt_a);
        e.mem.set_u32(other, if mode == 0 { vt_b } else { vt_a });
        let p1 = e.mem.alloc(0x10);
        let p2 = e.mem.alloc(0x10);
        e.mem.set_u32(p1, vt_a);
        e.mem.set_u32(p2, vt_a);
        match mode {
            1 => e.mem.set_u32(this + 0x30, 1),
            3 => build_pointer_list(e, this + 0x24, &[p1]),
            4 => {
                build_pointer_list(e, this + 0x24, &[0]);
                build_pointer_list(e, other + 0x24, &[p2]);
            }
            5 => {
                build_pointer_list(e, this + 0x24, &[p1]);
                build_pointer_list(e, other + 0x24, &[0]);
            }
            6 => {
                build_pointer_list(e, this + 0x24, &[p1]);
                build_pointer_list(e, other + 0x24, &[p2]);
            }
            7 => {
                build_pointer_list(e, this + 0x24, &[0, p1]);
                build_pointer_list(e, other + 0x24, &[0, p2]);
                e.mem.set_u32(this + 0x1c, p1);
            }
            8 => {
                e.mem.set_u32(other + 0x1c, p2);
            }
            9 | 10 => {
                build_pointer_list(e, this + 0x24, &[0, p1]);
                build_pointer_list(e, other + 0x24, &[0, p2]);
                e.mem.set_u32(this + 0x1c, p1);
                e.mem.set_u32(other + 0x1c, p2);
            }
            _ => {}
        }
        vec![this, other]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_aa90,
        av_object::scalar_deleting_destructor(Ptr<NiAVObject>, u32) -> Ptr<NiAVObject>
    ))
    .family(&NIMAIN)
    .goes_by_address(&[AV_OBJECT_DROP, NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        e.register(AV_OBJECT_DROP, |_, _| 0u32.into_ret());
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        vec![e.mem.alloc(0x9c), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_aac0,
        av_object::remove_property(Ptr<NiAVObject>, i32, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[LIST_REMOVE, NI_POINTER_ASSIGN])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        object_world(e);
        e.register(FAKE_DELETE, |_, _| Ret::default());
        e.register(FAKE_PROP_TYPE, |_, _| 2u32.into_ret());
        e.register(FAKE_PROP_TYPE_OTHER, |_, _| 5u32.into_ret());
        e.register(LIST_REMOVE, |e, a| {
            let val = e.mem.u32(a[2]);
            e.mem.set_u32(a[1], val);
            Ret::default()
        });
        e.register(NI_POINTER_ASSIGN, |e, a| {
            let val = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], val);
            Ret::default()
        });
        let vt_match = e.mem.alloc(0xa0);
        e.mem.set_u32(vt_match + 4, FAKE_DELETE);
        e.mem.set_u32(vt_match + 0x8c, FAKE_PROP_TYPE);
        let vt_other = e.mem.alloc(0xa0);
        e.mem.set_u32(vt_other + 4, FAKE_DELETE);
        e.mem.set_u32(vt_other + 0x8c, FAKE_PROP_TYPE_OTHER);
        let p_other = e.mem.alloc(0x10);
        let p_match = e.mem.alloc(0x10);
        let p_old = e.mem.alloc(0x10);
        e.mem.set_u32(p_other, vt_other);
        e.mem.set_u32(p_other + 4, 2);
        e.mem.set_u32(p_match, vt_match);
        e.mem.set_u32(p_match + 4, 3);
        e.mem.set_u32(p_old, vt_other);
        e.mem.set_u32(p_old + 4, 1);
        let this = e.mem.alloc(0x9c);
        let result = e.mem.alloc(4);
        e.mem.set_u32(result, p_old);
        let kind: i32 = match c.word(0) {
            0 => 7,
            1 => 2,
            2 => {
                build_pointer_list(e, this + 0x24, &[0, p_other]);
                2
            }
            _ => {
                build_pointer_list(e, this + 0x24, &[0, p_other, p_match]);
                2
            }
        };
        vec![this, kind as u32, result]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_b230,
        av_object::remove_property_discard(Ptr<NiAVObject>, i32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[LIST_REMOVE, NI_POINTER_ASSIGN])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        object_world(e);
        e.register(FAKE_DELETE, |_, _| Ret::default());
        e.register(FAKE_PROP_TYPE, |_, _| 2u32.into_ret());
        e.register(LIST_REMOVE, |e, a| {
            e.mem.set_u32(a[1], 0);
            Ret::default()
        });
        e.register(NI_POINTER_ASSIGN, |e, a| {
            let val = e.mem.u32(a[1]);
            e.mem.set_u32(a[0], val);
            Ret::default()
        });
        let vt = e.mem.alloc(0xa0);
        e.mem.set_u32(vt + 4, FAKE_DELETE);
        e.mem.set_u32(vt + 0x8c, FAKE_PROP_TYPE);
        let this = e.mem.alloc(0x9c);
        if c.word(0) != 0 {
            let prop = e.mem.alloc(0x10);
            e.mem.set_u32(prop, vt);
            e.mem.set_u32(prop + 4, 2);
            build_pointer_list(e, this + 0x24, &[prop]);
        }
        vec![this, 2]
    })
    .run()
    .assert_same();
}

#[test]
fn av_object_streaming_and_viewer_strings() {
    Diff::new(entry!(
        0x00a5_a510,
        av_object::load_binary(Ptr<NiAVObject>, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[POINT_DIFFERS, POINTER_ASSIGN])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        object_world(e);
        let mode = c.word(0);
        for (i, &b) in b"NiCollisionSwitch\0".iter().enumerate() {
            e.mem.set_u8(0x0109_b0f8 + i as u32, b);
        }
        register_stream_doubles(e);
        e.register(STREAM_GET_GROUP, |_, _| 0x4444u32.into_ret());
        e.register(FAKE_SET_GROUP, |_, _| Ret::default());
        e.register(FAKE_COLL_INIT, |_, _| Ret::default());
        e.register(FAKE_COLL_CONVERT, |_, _| Ret::default());
        let p_diff = u32::from(mode == 1);
        e.register_double(POINT_DIFFERS, move |_, _| p_diff.into_ret());
        let coll_vt = e.mem.alloc(0xb0);
        e.mem.set_u32(coll_vt + 0x98, FAKE_COLL_INIT);
        e.mem.set_u32(coll_vt + 0x9c, FAKE_COLL_CONVERT);
        let coll = e.mem.alloc(0x20);
        e.mem.set_u32(coll, coll_vt);
        let make_coll = mode == 0 || mode == 1;
        e.register_double(CREATE_OBJECT_BY_NAME, move |_, _| {
            if make_coll { coll } else { 0 }.into_ret()
        });
        e.register(POINTER_ASSIGN, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        e.register_double(FAKE_READ, move |e, a| {
            match a[2] {
                1 => e.mem.set_u8(a[1], u8::from(mode == 1)),
                2 => e.mem.set_u16(a[1], 0x05a5),
                4 => e.mem.set_u32(a[1], if mode == 0 { 1 } else { 0x1234_5678 }),
                _ => {}
            }
            a[2].into_ret()
        });
        let (bs_ver, nif_ver) = match mode {
            0 => (0x10, 0x0400_0000),
            1 => (0x10, 0x0401_000b),
            2 => (0x10, 0x0500_0000),
            3 => (0x22, 0x0a00_0101),
            _ => (0x22, 0x1402_0007),
        };
        let stream = make_stream(e, nif_ver, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        e.mem.set_u32(stream + 4, bs_ver);
        if mode == 1 {
            for (i, &b) in b"NiCollisionSwitch\0".iter().enumerate() {
                e.mem.set_u8(stream + 0x3bc + i as u32, b);
            }
        }
        let vt = e.mem.alloc(0x90);
        e.mem.set_u32(vt + 0x84, FAKE_SET_GROUP);
        let this = e.mem.alloc(0x9c);
        e.mem.set_u32(this, vt);
        if mode == 3 {
            e.mem.set_u32(this + 0x1c, coll);
        }
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_a7f0,
        av_object::link_object(Ptr<NiAVObject>, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[LIST_ADD_TAIL, LIST_ADD_HEAD, POINTER_ASSIGN, 0x00a8_9af0])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        object_world(e);
        let mode = c.word(0);
        e.register(FAKE_DELETE, |_, _| Ret::default());
        e.register(FAKE_COLL_CONVERT, |_, _| Ret::default());
        e.register(LIST_ADD_TAIL, |_, _| Ret::default());
        e.register(LIST_ADD_HEAD, |_, _| Ret::default());
        e.register(POINTER_ASSIGN, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            Ret::default()
        });
        let vt = e.mem.alloc(0xb0);
        e.mem.set_u32(vt + 4, FAKE_DELETE);
        e.mem.set_u32(vt + 0x9c, FAKE_COLL_CONVERT);
        let prop = e.mem.alloc(0x20);
        e.mem.set_u32(prop, vt);
        e.mem.set_u32(prop + 4, 2);
        let counts = std::rc::Rc::new(std::cell::Cell::new(0u32));
        let cnt = counts.clone();
        e.register_double(STREAM_GET_COUNT, move |_, _| {
            let n = cnt.get();
            cnt.set(n + 1);
            if n == 0 { 0 } else { 2 }.into_ret()
        });
        let objs = std::rc::Rc::new(std::cell::Cell::new(0u32));
        let oc = objs.clone();
        e.register_double(STREAM_GET_OBJECT, move |_, _| {
            let n = oc.get();
            oc.set(n + 1);
            match n {
                0 => 0,
                1 => prop,
                2 => 0,
                _ => {
                    if mode == 2 {
                        prop
                    } else {
                        0
                    }
                }
            }
            .into_ret()
        });
        let version = match mode {
            0 => 0x0401_0007,
            1 => 0x0500_0000,
            _ => 0x1402_0007,
        };
        let stream = make_stream(e, version, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![e.mem.alloc(0x9c), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_a900,
        av_object::save_binary(Ptr<NiAVObject>, Ptr)
    ))
    .family(&NIMAIN)
    .family(&SCENE)
    .goes_by_address(&[NI_ALLOC, NI_FREE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        object_world(e);
        register_stream_doubles(e);
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        e.register(NI_FREE, |_, _| Ret::default());
        e.register(FAKE_WRITE, |_, a| a[2].into_ret());
        e.register(FAKE_SAVE_LINK, |_, _| Ret::default());
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        let this = e.mem.alloc(0x9c);
        e.mem.set_u32(this + 0x30, 0x0008_000f);
        if c.word(0) != 0 {
            build_pointer_list(e, this + 0x24, &[0x4444, 0x5555]);
            e.mem.set_u32(this + 0x1c, 0x6666);
        }
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_ad00,
        av_object::get_viewer_strings(Ptr<NiAVObject>, Ptr<NiTArray>)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[STRINGS_SET_AT, NI_ALLOC])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        object_world(e);
        all_viewer_doubles(e);
        e.mem.set_u32(0x011f_4280, 0x5151_4280);
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        e.register(0x00a3_05b0, |_, _| 0u32.into_ret());
        e.register(BOUND_VIEWER_STRING, |_, a| (0x6b00_0000 ^ a[0]).into_ret());
        let this = e.mem.alloc(0x9c);
        if c.word(0) != 0 {
            e.mem.set_u32(this + 0x30, 0x0000_3801 | 0x0000_000e);
            let bound = e.mem.alloc(0x10);
            e.mem.set_u32(this + 0x20, bound);
            e.mem.set_u32(this + 0x1c, 0x7777);
        }
        let strings = make_viewer_strings(e, 2, 4);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
