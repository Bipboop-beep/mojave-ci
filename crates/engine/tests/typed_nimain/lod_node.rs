//! Differential tests for `NiLODNode` (`00a99110`..`00a99760`).

use super::math_world::{
    all_viewer_doubles, make_rtti, make_stream, make_viewer_strings, object_world,
    register_stream_doubles, FAKE_STREAM_REG_OBJ, ROUNDING_BY_THREAD,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{lod_node, NIMAIN};

const FORCED_LOD_LEVEL: u32 = 0x011a_bdf4;
const AV_UPDATE_WORLD: u32 = 0x00a6_8c60;
const AV_CULL: u32 = 0x00a5_9e00;
const NODE_CONSTRUCT: u32 = 0x00a5_ecb0;
const SWITCH_COPY_MEMBERS: u32 = 0x00a9_3c00;
const MATRIX_EQ: u32 = 0x004d_9ae0;
const POINT_DIFFERS: u32 = 0x0043_9090;
const MEMCPY: u32 = 0x00ec_44d0;
const NODE_DESTRUCT: u32 = 0x00a5_e930;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const NOTHING_STUB: u32 = 0x00a8_9af0;
const POINTER_ASSIGN: u32 = 0x0066_b0d0;
const STREAM_GET_OBJECT: u32 = 0x00a6_3430;
const STREAM_GET_COUNT: u32 = 0x00a6_3460;
const FAKE_READ: u32 = 0x00ff_2900;
const FAKE_WRITE: u32 = 0x00ff_2904;
const FAKE_SAVE_LINK: u32 = 0x00ff_2908;
const FAKE_SLOT_BASE: u32 = 0x00ff_2920;

fn make_lod_vtable(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(0xc0);
    for slot in [
        0x04u32, 0x08, 0x54, 0x5c, 0x60, 0x8c, 0x90, 0x94, 0x98, 0xa4,
    ] {
        let addr = FAKE_SLOT_BASE + slot;
        e.mem.set_u32(vt + slot, addr);
        e.register(addr, |_, _| Ret::default());
    }
    vt
}

fn make_lod_data(e: &mut Engine, vt: u32, refs: u32) -> u32 {
    let d = e.mem.alloc(0x28);
    e.mem.set_u32(d, vt);
    e.mem.set_u32(d + 4, refs);
    d
}

#[test]
fn lod_node_updates_visibility_and_lifecycle() {
    Diff::new(entry!(0x00a9_94c0, lod_node::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_9110, lod_node::update_world_data(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[AV_UPDATE_WORLD])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            e.register(AV_UPDATE_WORLD, |_, _| Ret::default());
            let vt = make_lod_vtable(e);
            let this = e.mem.alloc(0xd4);
            if c.word(0) != 0 {
                let d = make_lod_data(e, vt, 1);
                e.mem.set_u32(this + 0xcc, d);
            }
            vec![this, e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_9140, lod_node::on_visible(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[AV_CULL, ARRAY_SET_AT])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            e.map(0x011a_b000, 0x1000);
            e.register(AV_CULL, |_, _| Ret::default());
            e.register(ARRAY_SET_AT, |_, _| Ret::default());
            let vt = make_lod_vtable(e);
            let mode = c.word(0);
            e.register_double(FAKE_SLOT_BASE + 0x8c, move |_, _| {
                if mode == 3 { 0xffff_ffffu32 } else { 2 }.into_ret()
            });
            e.register(FAKE_SLOT_BASE + 0x98, |_, _| 3u32.into_ret());
            e.mem
                .set_u32(FORCED_LOD_LEVEL, if mode == 2 { 1 } else { 0xffff_ffffu32 });
            let this = e.mem.alloc(0xd4);
            e.mem.set_u8(this + 0xd0, u8::from(mode != 0));
            if mode != 0 {
                let d = make_lod_data(e, vt, 1);
                e.mem.set_u32(this + 0xcc, d);
            }
            let child = e.mem.alloc(0x20);
            e.mem.set_u32(child, vt);
            let children = e.mem.alloc(16);
            e.mem.set_u32(children, if mode == 4 { 0 } else { child });
            e.mem.set_u32(this + 0xa0, children);
            e.mem.set_u16(this + 0xa6, 3);
            let revs = e.mem.alloc(16);
            e.mem.set_u32(this + 0xc0, revs);
            let culler = e.mem.alloc(0x20);
            e.mem.set_u32(culler + 0x0c, 0x9999);
            vec![this, culler]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_91d0, lod_node::update_all_children(Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[ARRAY_SET_AT])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 2]), Input::Of(&[0x3f80_0000, 0x7f80_0001])])
        .setup(|e, c| {
            e.register(ARRAY_SET_AT, |_, _| Ret::default());
            let vt = make_lod_vtable(e);
            let child_a = e.mem.alloc(0x10);
            let child_b = e.mem.alloc(0x10);
            e.mem.set_u32(child_a, vt);
            e.mem.set_u32(child_b, vt);
            let children = e.mem.alloc(16);
            e.mem.set_u32(children, child_a);
            e.mem.set_u32(children + 4, 0);
            e.mem.set_u32(children + 8, child_b);
            let revs = e.mem.alloc(16);
            e.mem.set_u32(revs, 5);
            e.mem.set_u32(revs + 4, 0);
            e.mem.set_u32(revs + 8, 9);
            let this = e.mem.alloc(0xd4);
            e.mem.set_u32(this + 0xa0, children);
            e.mem.set_u16(this + 0xa6, 3);
            e.mem.set_u8(this + 0xac, c.word(0) as u8);
            e.mem.set_u32(this + 0xb4, c.word(1));
            e.mem.set_u32(this + 0xb8, 9);
            e.mem.set_u32(this + 0xc0, revs);
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_9340, lod_node::set_lod_data(Ptr, Ptr)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            object_world(e);
            let vt = make_lod_vtable(e);
            let old = make_lod_data(e, vt, 1);
            let new = make_lod_data(e, vt, 1);
            let this = e.mem.alloc(0xd4);
            e.mem.set_u32(this + 0xcc, old);
            let arg = match c.word(0) {
                0 => old,
                1 => 0,
                _ => new,
            };
            vec![this, arg]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_9390, lod_node::copy_members(Ptr, Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[SWITCH_COPY_MEMBERS])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            object_world(e);
            e.register(SWITCH_COPY_MEMBERS, |_, _| Ret::default());
            let vt = make_lod_vtable(e);
            let dup = make_lod_data(e, vt, 0);
            e.register_double(FAKE_SLOT_BASE + 0x94, move |_, _| dup.into_ret());
            let this = e.mem.alloc(0xd4);
            let clone = e.mem.alloc(0xd4);
            match c.word(0) {
                0 => {
                    let old = make_lod_data(e, vt, 1);
                    e.mem.set_u32(clone + 0xcc, old);
                }
                1 => {
                    let src = make_lod_data(e, vt, 1);
                    e.mem.set_u32(this + 0xcc, src);
                }
                _ => (),
            }
            vec![this, clone, e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_9470, lod_node::destruct(Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NI_FREE, NODE_DESTRUCT])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            object_world(e);
            e.register(NI_FREE, |_, _| Ret::default());
            e.register(NODE_DESTRUCT, |_, _| Ret::default());
            let vt = make_lod_vtable(e);
            let this = e.mem.alloc(0xd4);
            if c.word(0) != 0 {
                let d = make_lod_data(e, vt, 1);
                e.mem.set_u32(this + 0xcc, d);
            }
            e.mem.set_u32(this + 0xc0, 0x3333);
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_9670,
        lod_node::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_FREE, NODE_DESTRUCT, NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        object_world(e);
        e.register(NI_FREE, |_, _| Ret::default());
        e.register(NODE_DESTRUCT, |_, _| Ret::default());
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        vec![e.mem.alloc(0xd4), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a9_9710, lod_node::create_object() -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[NI_NEW, NODE_CONSTRUCT, NI_ALLOC])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let ok = c.word(0) != 0;
            e.register_double(NI_NEW, move |e, a| {
                if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
            });
            e.register(NODE_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_96a0, lod_node::create_clone(Ptr, Ptr) -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[NI_NEW, NODE_CONSTRUCT, NI_ALLOC, SWITCH_COPY_MEMBERS])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .expect_stops(|c| c.word(0) == 0)
        .setup(|e, c| {
            object_world(e);
            let ok = c.word(0) != 0;
            e.register_double(NI_NEW, move |e, a| {
                if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
            });
            e.register(NODE_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
            e.register(SWITCH_COPY_MEMBERS, |_, _| Ret::default());
            vec![e.mem.alloc(0xd4), e.mem.alloc(0x10)]
        })
        .run()
        .assert_same();
}

#[test]
fn lod_node_streaming_equality_and_viewer_strings() {
    Diff::new(entry!(0x00a9_9270, lod_node::link_object(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NOTHING_STUB, POINTER_ASSIGN])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0x0a00_010b, 0x0a00_010c])])
        .setup(|e, c| {
            object_world(e);
            let vt = make_lod_vtable(e);
            let lod = make_lod_data(e, vt, 1);
            e.register(STREAM_GET_COUNT, |_, _| 0u32.into_ret());
            let idx = std::rc::Rc::new(std::cell::Cell::new(0u32));
            let ic = idx.clone();
            e.register_double(STREAM_GET_OBJECT, move |_, _| {
                let n = ic.get();
                ic.set(n + 1);
                if n >= 2 { lod } else { 0 }.into_ret()
            });
            let stream = make_stream(e, c.word(0), FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![e.mem.alloc(0xd4), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_92e0,
        lod_node::register_streamables(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        object_world(e);
        let mode = c.word(0);
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        e.register_double(FAKE_STREAM_REG_OBJ, move |_, _| {
            u32::from(mode != 0).into_ret()
        });
        let vt = make_lod_vtable(e);
        let this = e.mem.alloc(0xd4);
        if mode == 2 {
            let lod = make_lod_data(e, vt, 1);
            e.mem.set_u32(this + 0xcc, lod);
        }
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a9_9310, lod_node::save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NOTHING_STUB])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            register_stream_doubles(e);
            e.register(NOTHING_STUB, |_, _| Ret::default());
            e.register(FAKE_WRITE, |_, a| a[2].into_ret());
            e.register(FAKE_SAVE_LINK, |_, _| Ret::default());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            let this = e.mem.alloc(0xd4);
            e.mem.set_u32(this + 0xcc, 0x4567);
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_9400, lod_node::is_equal(Ptr, Ptr) -> bool))
        .family(&NIMAIN)
        .goes_by_address(&[MATRIX_EQ, POINT_DIFFERS])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .family(&engine_typed::dispatch::DISPATCH)
        .setup(|e, c| {
            object_world(e);
            let mode = c.word(0);
            e.register(MATRIX_EQ, |_, _| 1u32.into_ret());
            e.register(POINT_DIFFERS, |_, _| 0u32.into_ret());
            let vt_a = make_lod_vtable(e);
            let vt_b = e.mem.alloc(0xc0);
            let rtti_a = make_rtti(e, b"NiLODNode", 0);
            let rtti_other = make_rtti(e, b"Other", 0);
            let rtti_b = 0x00ff_29f0;
            e.mem.set_u32(vt_b + 8, rtti_b);
            e.register_double(FAKE_SLOT_BASE + 8, move |_, _| rtti_a.into_ret());
            e.register_double(rtti_b, move |_, _| {
                if mode == 4 { rtti_other } else { rtti_a }.into_ret()
            });
            e.register_double(FAKE_SLOT_BASE + 0x5c, move |_, _| {
                u32::from(mode != 5).into_ret()
            });
            let a = e.mem.alloc(0xd4);
            let b = e.mem.alloc(0xd4);
            e.mem.set_u32(a, vt_a);
            e.mem.set_u32(b, vt_a);
            if mode == 0 {
                e.mem.set_u32(b + 0xb0, 1);
            }
            let da = make_lod_data(e, vt_a, 1);
            let db = make_lod_data(e, vt_b, 1);
            match mode {
                1 => e.mem.set_u32(a + 0xcc, da),
                2 => e.mem.set_u32(b + 0xcc, db),
                3 => (),
                _ => {
                    e.mem.set_u32(a + 0xcc, da);
                    e.mem.set_u32(b + 0xcc, db);
                }
            }
            vec![a, b]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_94d0, lod_node::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NI_NEW, NI_ALLOC, NI_FREE, MEMCPY])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            object_world(e);
            register_stream_doubles(e);
            e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
            e.register(NI_FREE, |_, _| Ret::default());
            e.register(MEMCPY, |e, a| {
                if a[2] != 0 {
                    let bytes = e.mem.bytes(a[1], a[2]);
                    e.mem.write(a[0], &bytes);
                }
                a[0].into_ret()
            });
            let mode = c.word(0);
            let version = if mode == 0 { 0x0a00_010c } else { 0x0a00_010b };
            let stream = make_stream(e, version, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            let vt = make_lod_vtable(e);
            let this = super::math_world::stream_object(e, 0xd4, b"NiLODNode");
            let old = make_lod_data(e, vt, 1);
            e.mem.set_u32(this + 0xcc, old);
            let words = std::rc::Rc::new(std::cell::RefCell::new(
                match mode {
                    1 => vec![0u32, 0],
                    _ => vec![
                        0,
                        0,
                        0,
                        0,
                        2u32,
                        0x3f80_0000,
                        0x4120_0000,
                        0x4120_0000,
                        0x7f80_0001,
                    ],
                }
                .into_iter(),
            ));
            let wc = words.clone();
            e.register_double(FAKE_READ, move |e, a| {
                if a[2] != 4 || (a[1] >= this && a[1] < this + 0xd4) {
                    for i in 0..a[2] {
                        e.mem.set_u8(a[1] + i, 0);
                    }
                } else {
                    let v = wc.borrow_mut().next().unwrap_or(0);
                    e.mem.set_u32(a[1], v);
                }
                a[2].into_ret()
            });
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_9760, lod_node::get_viewer_strings(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[ARRAY_SET_AT, NI_ALLOC])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            object_world(e);
            all_viewer_doubles(e);
            let vt = make_lod_vtable(e);
            let this = e.mem.alloc(0xd4);
            if c.word(0) != 0 {
                let d = make_lod_data(e, vt, 1);
                e.mem.set_u32(this + 0xcc, d);
            }
            let strings = make_viewer_strings(e, 8, 4);
            vec![this, strings]
        })
        .run()
        .assert_same();
}
