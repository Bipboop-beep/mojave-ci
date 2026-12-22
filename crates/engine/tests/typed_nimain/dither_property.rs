//! Differential tests for `NiDitherProperty` (`00a95190`, `00a9a5e0`..`00a9a670`).

use super::math_world::{
    absorb_net_reads, all_viewer_doubles, make_stream, make_viewer_strings, object_world,
    register_stream_doubles,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{dither_property, NIMAIN};

const NI_NEW: u32 = 0x00aa_13e0;
const PROPERTY_COPY_MEMBERS: u32 = 0x00a5_d7a0;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const FAKE_READ: u32 = 0x00ff_23c0;
const FAKE_WRITE: u32 = 0x00ff_23c4;
const FAKE_SAVE_LINK: u32 = 0x00ff_23c8;

#[test]
fn dither_property_rtti_factory_clone_load_and_viewer_strings() {
    Diff::new(entry!(0x00a9_a5e0, dither_property::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_a640, dither_property::create_object() -> Ptr))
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

    Diff::new(entry!(
        0x00a9_a5f0,
        dither_property::create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, PROPERTY_COPY_MEMBERS])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0x0000, 0x8001])])
    .setup(|e, c| {
        object_world(e);
        e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(PROPERTY_COPY_MEMBERS, |_, _| Ret::default());
        let this = e.mem.alloc(0x1c);
        e.mem.set_u16(this + 0x18, c.word(0) as u16);
        vec![this, 0x77]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a9_5190, dither_property::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0x0a00_0101, 0x0a00_0102])])
        .setup(|e, c| {
            object_world(e);
            register_stream_doubles(e);
            e.register(0x00ff_23cc, |_, _| Ret::default());
            let vt = e.mem.alloc(0x100);
            e.mem.set_u32(vt + 0x84, 0x00ff_23cc);
            e.register(FAKE_READ, |e, a| {
                if a[2] == 2 {
                    e.mem.set_u16(a[1], 0x1235);
                } else if a[2] == 4 {
                    e.mem.set_u32(a[1], 0);
                }
                a[2].into_ret()
            });
            let stream = make_stream(e, c.word(0), FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            absorb_net_reads(e, stream);
            e.mem.set_u16(stream + 0x288, 0xfff3);
            let this = e.mem.alloc(0x1c);
            e.mem.set_u32(this, vt);
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_a670,
        dither_property::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[STRINGS_SET_AT, 0x00aa_1070])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 3])])
    .setup(|e, c| {
        object_world(e);
        all_viewer_doubles(e);
        let this = e.mem.alloc(0x1c);
        e.mem.set_u16(this + 0x18, c.word(0) as u16);
        let strings = make_viewer_strings(e, 4, 4);
        vec![this, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
