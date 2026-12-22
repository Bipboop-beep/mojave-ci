//! Differential tests for `NiVertexColorProperty` (`00a5f090`..`00a5f3a0`).

use super::math_world::{
    all_viewer_doubles, make_pointer_map, make_stream, make_viewer_strings, object_world,
    register_stream_doubles,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{vertex_color_property, NIMAIN};

const PROPERTY_IS_EQUAL: u32 = 0x00a6_2140;
const PROPERTY_COPY_MEMBERS: u32 = 0x00a5_d7a0;
const CLONE_MAP_SET_AT: u32 = 0x00b5_7ea0;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_NEW: u32 = 0x00aa_13e0;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const FAKE_READ: u32 = 0x00ff_3300;
const FAKE_WRITE: u32 = 0x00ff_3304;
const FAKE_SAVE_LINK: u32 = 0x00ff_3308;

#[test]
fn vertex_color_property_equality_enum_viewers_and_lifecycle() {
    Diff::new(entry!(
        0x00a5_f090,
        vertex_color_property::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[PROPERTY_IS_EQUAL])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        e.register_double(PROPERTY_IS_EQUAL, move |_, _| {
            u32::from(mode != 0).into_ret()
        });
        let a = e.mem.alloc(0x1c);
        let b = e.mem.alloc(0x1c);
        e.mem.set_u16(a + 0x18, 0x0028);
        e.mem.set_u16(
            b + 0x18,
            match mode {
                1 => 0x0018, // different source mode
                2 => 0x0020, // different lighting mode
                3 => 0x002f, // unrelated low bits differ, source/lighting match
                _ => 0x0028,
            },
        );
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_f0d0,
        vertex_color_property::source_mode_viewer_string(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 99])])
    .setup(|e, c| {
        all_viewer_doubles(e);
        let name = e.mem.alloc(16);
        e.mem.set_cstr(name, b"Source Mode");
        vec![name, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_f160,
        vertex_color_property::lighting_mode_viewer_string(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 7])])
    .setup(|e, c| {
        all_viewer_doubles(e);
        let name = e.mem.alloc(16);
        e.mem.set_cstr(name, b"Lighting Mode");
        vec![name, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_f280,
        vertex_color_property::create_object() -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_world(e);
        let ok = c.word(0) != 0;
        e.register_double(NI_NEW, move |e, a| {
            if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
        });
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn vertex_color_property_clone_load_and_viewer_strings() {
    Diff::new(entry!(
        0x00a5_f210,
        vertex_color_property::create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[CLONE_MAP_SET_AT, NI_NEW, PROPERTY_COPY_MEMBERS])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        object_world(e);
        let mode = c.word(0);
        if mode == 2 {
            e.map(0, 0x20);
        }
        e.register_double(NI_NEW, move |e, a| {
            if mode == 2 { 0 } else { e.mem.alloc(a[0]) }.into_ret()
        });
        e.register(PROPERTY_COPY_MEMBERS, |_, _| Ret::default());
        let this = e.mem.alloc(0x1c);
        e.mem
            .set_u32(this + 0x0c, if mode == 0 { 0 } else { 0x1234 });
        e.mem.set_u16(this + 0x18, 0x0028);
        let cloning = e.mem.alloc(0x10);
        let pmap = make_pointer_map(e, &[]);
        e.mem.set_u32(cloning, pmap);
        e.mem.set_u32(cloning + 4, pmap);
        vec![this, cloning]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_f2b0,
        vertex_color_property::load_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0x0401_0000, 0x0a00_0102, 0x1401_0002])])
    .setup(|e, c| {
        object_world(e);
        register_stream_doubles(e);
        e.register(0x00ff_330c, |_, _| Ret::default());
        let vt = e.mem.alloc(0x90);
        e.mem.set_u32(vt + 0x84, 0x00ff_330c);
        let seq = std::rc::Rc::new(std::cell::Cell::new(0u32));
        let s = seq.clone();
        e.register_double(FAKE_READ, move |e, a| {
            let step = s.get();
            s.set(step + 1);
            if a[2] == 2 {
                e.mem.set_u16(a[1], 0x0015);
            } else if a[2] == 4 {
                e.mem.set_u32(a[1], if step % 2 == 0 { 0x12 } else { 0x05 });
            }
            a[2].into_ret()
        });
        let stream = make_stream(e, c.word(0), FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        super::math_world::absorb_net_reads(e, stream);
        e.mem.set_u16(stream + 0x288, 0x00ff);
        let this = e.mem.alloc(0x1c);
        e.mem.set_u32(this, vt);
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a5_f3a0,
        vertex_color_property::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[ARRAY_SET_AT, NI_ALLOC])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0x0000, 0x0018, 0x0028, 0x0030])])
    .setup(|e, c| {
        object_world(e);
        all_viewer_doubles(e);
        let this = e.mem.alloc(0x1c);
        e.mem.set_u16(this + 0x18, c.word(0) as u16);
        let strings = make_viewer_strings(e, 1, 4);
        vec![this, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
