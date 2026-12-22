//! Differential tests for `NiCollisionObject` (`gamebryo-024`, 10 functions).

use super::math_world::{
    make_rtti, make_stream, make_viewer_strings, object_viewer_doubles, object_world,
    register_stream_doubles,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::nimain::{collision_object, NIMAIN};

const AV_SET_COLLISION: u32 = 0x0062_bc90;
const NOTHING_STUB: u32 = 0x00a8_9af0;
const NI_ALLOC: u32 = 0x00aa_1070;
const ARRAY_SET_AT: u32 = 0x0096_ae90;

const FAKE_REG_STREAM: u32 = 0x00ff_6540;
const FAKE_SAVE_LINK: u32 = 0x00ff_6544;
const FAKE_GET_RTTI: u32 = 0x00ff_6548;
const FAKE_ADD_VIEWER: u32 = 0x00ff_654c;
const FAKE_READ: u32 = 0x00ff_6550;
const FAKE_WRITE: u32 = 0x00ff_6554;

fn setup_world(e: &mut Engine) {
    object_world(e);
    register_stream_doubles(e);
    e.register(FAKE_READ, |e, a| {
        e.mem.set_u32(a[1], 0);
        a[2].into_ret()
    });
    e.register_double(AV_SET_COLLISION, |_, _| Ret::default());
    e.register(NOTHING_STUB, |_, _| Ret::default());
    e.register(FAKE_REG_STREAM, |_, _| 1u32.into_ret());
    e.register(FAKE_SAVE_LINK, |_, _| Ret::default());
    e.register(FAKE_ADD_VIEWER, |_, _| Ret::default());
}

#[test]
fn collision_object_rtti_construct_and_scene_binding() {
    Diff::new(entry!(0x00a8_10a0, collision_object::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a8_10b0,
        collision_object::set_scene_graph_object(Ptr, Ptr)
    ))
    .goes_by_address(&[0x0062_bc90])
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_world(e);
        let this = e.mem.alloc(0x10);
        let obj = if c.word(0) == 0 {
            0
        } else {
            let p = e.mem.alloc(0x24);
            e.mem
                .set_u32(p + 0x1c, if c.word(0) == 1 { this } else { 0 });
            p
        };
        vec![this, obj]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_10d0,
        collision_object::construct(Ptr, Ptr) -> Ptr
    ))
    .goes_by_address(&[0x0062_bc90])
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_world(e);
        let this = e.mem.alloc(0x10);
        let obj = if c.word(0) == 0 {
            0
        } else {
            let p = e.mem.alloc(0x24);
            e.mem
                .set_u32(p + 0x1c, if c.word(0) == 1 { this } else { 0 });
            p
        };
        vec![this, obj]
    })
    .run()
    .assert_same();
}

#[test]
fn collision_object_streaming_equality_and_viewer_strings() {
    Diff::new(entry!(0x00a8_0fd0, collision_object::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .setup(|e, _| {
            setup_world(e);
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![e.mem.alloc(0x10), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a8_0ff0, collision_object::link_object(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NOTHING_STUB])
        .setup(|e, _| {
            setup_world(e);
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            super::math_world::stream_links(e, stream, &[], 0, &[], 0x4444_5555);
            vec![e.mem.alloc(0x10), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a8_1010,
        collision_object::register_streamables(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_world(e);
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        let reg_ok = u32::from(c.word(0) != 0);
        e.register_double(super::math_world::FAKE_STREAM_REG_OBJ, move |_, _| {
            reg_ok.into_ret()
        });
        let this = e.mem.alloc(0x10);
        if c.word(0) == 2 {
            let vt = e.mem.alloc(0x60);
            e.mem.set_u32(vt + 0x54, FAKE_REG_STREAM);
            let scene_obj = e.mem.alloc(0x10);
            e.mem.set_u32(scene_obj, vt);
            e.mem.set_u32(this + 8, scene_obj);
        }
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a8_1040, collision_object::save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NOTHING_STUB])
        .setup(|e, _| {
            setup_world(e);
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            let this = e.mem.alloc(0x10);
            e.mem.set_u32(this + 8, 0x1122_3344);
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a8_1060,
        collision_object::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_world(e);
        let rtti = make_rtti(e, b"NiCollisionObject", 0);
        e.register_double(FAKE_GET_RTTI, move |_, _| rtti.into_ret());
        let vt = e.mem.alloc(0x10);
        e.mem.set_u32(vt + 8, FAKE_GET_RTTI);
        let a = e.mem.alloc(0x10);
        e.mem.set_u32(a, vt);
        if c.word(0) != 1 {
            e.mem.set_u32(a + 8, 0x2222_3333);
        }
        let b = if c.word(0) == 0 {
            0
        } else {
            let p = e.mem.alloc(0x10);
            e.mem.set_u32(p, vt);
            p
        };
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_1100,
        collision_object::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, ARRAY_SET_AT])
    .setup(|e, _| {
        object_world(e);
        object_viewer_doubles(e);
        e.register(FAKE_ADD_VIEWER, |_, _| Ret::default());
        let rtti_name = e.mem.alloc(24);
        e.mem.set_cstr(rtti_name, b"NiCollisionObject");
        e.mem.set_u32(0x011f_4ad4, rtti_name);
        let vt = e.mem.alloc(0x70);
        e.mem.set_u32(vt + 0x64, FAKE_ADD_VIEWER);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this, vt);
        let strings = make_viewer_strings(e, 1, 2);
        vec![this, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_1160,
        collision_object::add_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, ARRAY_SET_AT])
    .setup(|e, _| {
        object_world(e);
        object_viewer_doubles(e);
        let rtti_name = e.mem.alloc(24);
        e.mem.set_cstr(rtti_name, b"NiCollisionObject");
        e.mem.set_u32(0x011f_4ad4, rtti_name);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this + 8, 0x3344_5566);
        let strings = make_viewer_strings(e, 1, 2);
        vec![this, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
