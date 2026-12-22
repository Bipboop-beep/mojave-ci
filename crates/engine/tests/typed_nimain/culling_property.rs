//! Differential tests for `NiCullingProperty` (`gamebryo-024`, 9 functions).

use super::math_world::{
    make_stream, make_viewer_strings, object_viewer_doubles, object_world, register_stream_doubles,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::nimain::{culling_property, NIMAIN};

const CULLING_DEFAULT_SLOT: u32 = 0x011f_5d28;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_ALLOC: u32 = 0x00aa_1070;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const PROPERTY_SAVE_BINARY: u32 = 0x00a5_d7b0;
const PROPERTY_COPY_MEMBERS: u32 = 0x00a5_d7a0;
const PROPERTY_IS_EQUAL: u32 = 0x00a6_2140;

const FAKE_DELETE_THIS: u32 = 0x00ff_6530;
const FAKE_READ: u32 = 0x00ff_6534;
const FAKE_WRITE: u32 = 0x00ff_6538;
const FAKE_SAVE_LINK: u32 = 0x00ff_653c;

fn setup_world(e: &mut Engine) {
    object_world(e);
    register_stream_doubles(e);
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
    e.register(PROPERTY_SAVE_BINARY, |_, _| Ret::default());
    e.register(PROPERTY_COPY_MEMBERS, |_, _| Ret::default());
    e.register(FAKE_DELETE_THIS, |_, _| Ret::default());
}

#[test]
fn culling_property_lifecycle_sdm_and_equality() {
    Diff::new(entry!(0x00a8_f520, culling_property::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a8_f580,
        culling_property::create_object() -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        if c.word(0) == 0 {
            e.register(NI_NEW, |_, _| 0u32.into_ret());
        }
        vec![]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_f530,
        culling_property::create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, PROPERTY_COPY_MEMBERS])
    .setup(|e, _| {
        setup_world(e);
        let this = e.mem.alloc(0x1c);
        e.mem.set_u16(this + 0x18, 0x0003);
        vec![this, 0x1234_5678]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a8_f5b0, culling_property::sdm_init()))
        .family(&NIMAIN)
        .goes_by_address(&[NI_NEW])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            setup_world(e);
            if c.word(0) == 0 {
                e.register(NI_NEW, |_, _| 0u32.into_ret());
            } else if c.word(0) == 2 {
                let vt = e.mem.alloc(8);
                e.mem.set_u32(vt + 4, FAKE_DELETE_THIS);
                let old = e.mem.alloc(0x1c);
                e.mem.set_u32(old, vt);
                e.mem.set_u32(old + 4, 1);
                e.mem.set_u32(CULLING_DEFAULT_SLOT, old);
            }
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a8_f620, culling_property::sdm_shutdown()))
        .family(&NIMAIN)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            setup_world(e);
            if c.word(0) != 0 {
                let vt = e.mem.alloc(8);
                e.mem.set_u32(vt + 4, FAKE_DELETE_THIS);
                let old = e.mem.alloc(0x1c);
                e.mem.set_u32(old, vt);
                e.mem.set_u32(old + 4, c.word(0));
                e.mem.set_u32(CULLING_DEFAULT_SLOT, old);
            }
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_a5b0,
        culling_property::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[PROPERTY_IS_EQUAL])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let base_eq = u32::from(c.word(0) != 0);
        e.register_double(PROPERTY_IS_EQUAL, move |_, _| base_eq.into_ret());
        let a = e.mem.alloc(0x1c);
        let b = e.mem.alloc(0x1c);
        e.mem.set_u16(a + 0x18, 0x0001);
        e.mem
            .set_u16(b + 0x18, if c.word(0) == 1 { 0x0003 } else { 0x0002 });
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn culling_property_streaming_and_viewer_strings() {
    Diff::new(entry!(0x00a8_15c0, culling_property::save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[PROPERTY_SAVE_BINARY])
        .setup(|e, _| {
            setup_world(e);
            e.register(FAKE_WRITE, |_, a| a[2].into_ret());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            let this = e.mem.alloc(0x1c);
            e.mem.set_u16(this + 0x18, 0x0001);
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a8_f650, culling_property::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .setup(|e, _| {
            setup_world(e);
            e.register(FAKE_READ, |e, a| {
                e.mem.set_u16(a[1], 1);
                a[2].into_ret()
            });
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![e.mem.alloc(0x1c), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a8_f690,
        culling_property::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, ARRAY_SET_AT])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_world(e);
        object_viewer_doubles(e);
        let rtti_name = e.mem.alloc(24);
        e.mem.set_cstr(rtti_name, b"NiCullingProperty");
        e.mem.set_u32(0x011f_5d20, rtti_name);
        let this = e.mem.alloc(0x1c);
        e.mem.set_u16(this + 0x18, u16::from(c.word(0) != 0));
        let strings = make_viewer_strings(e, 1, 2);
        vec![this, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
