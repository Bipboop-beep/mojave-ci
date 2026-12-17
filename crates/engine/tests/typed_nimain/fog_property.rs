//! Differential tests for `NiFogProperty` (`00a99e50`..`00a9a2a0`).

use super::math_world::{
    all_viewer_doubles, make_pointer_map, make_stream, make_viewer_strings, object_world,
    register_stream_doubles, ROUNDING_BY_THREAD,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{fog_property, NIMAIN};

const NI_ALLOC: u32 = 0x00aa_1070;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SPRINTF: u32 = 0x00a3_05b0;
const PROPERTY_COPY_MEMBERS: u32 = 0x00a5_d7a0;
const PROPERTY_SAVE_BINARY: u32 = 0x00a5_d7b0;
const BASE_IS_EQUAL: u32 = 0x00a6_2140;
const COLORS_DIFFER: u32 = 0x0043_9090;
const COLOR_GET_VIEWER_STRING: u32 = 0x00a6_96c0;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const FOG_DEFAULT_SLOT: u32 = 0x011f_5f3c;
const FOG_DEFAULT_COLOR: u32 = 0x011f_4998;
const TEXT_FUNCTION: u32 = 0x010a_0ea8;
const FAKE_READ: u32 = 0x00ff_2400;
const FAKE_WRITE: u32 = 0x00ff_2404;
const FAKE_SAVE_LINK: u32 = 0x00ff_2408;
const FAKE_DELETE_THIS: u32 = 0x00ff_240c;

fn init_fog_globals(e: &mut Engine) {
    object_world(e);
    e.mem.set_f32(FOG_DEFAULT_COLOR, 0.25);
    e.mem.set_f32(FOG_DEFAULT_COLOR + 4, 0.5);
    e.mem.set_f32(FOG_DEFAULT_COLOR + 8, 0.75);
}

#[test]
fn fog_property_construct_factory_default_and_clone() {
    Diff::new(entry!(
        0x00a9_9e50,
        fog_property::get_viewer_string(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(NI_SPRINTF, |_, _| Ret::default());
        let name = e.mem.alloc(8);
        e.mem.write(name, b"Func\0");
        vec![name, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a9_9ed0, fog_property::construct(Ptr) -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            init_fog_globals(e);
            vec![e.mem.alloc(0x2c)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_9fd0, fog_property::create_object() -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[NI_NEW])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            init_fog_globals(e);
            let ok = c.word(0) != 0;
            e.register_double(NI_NEW, move |e, a| {
                if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
            });
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_a090, fog_property::init_default()))
        .family(&NIMAIN)
        .goes_by_address(&[NI_NEW])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            init_fog_globals(e);
            let mode = c.word(0);
            e.register_double(NI_NEW, move |e, a| {
                if mode == 0 { 0 } else { e.mem.alloc(a[0]) }.into_ret()
            });
            e.register(FAKE_DELETE_THIS, |_, _| Ret::default());
            if mode != 2 {
                let vt = e.mem.alloc(0x10);
                e.mem.set_u32(vt + 4, FAKE_DELETE_THIS);
                let prev = e.mem.alloc(0x2c);
                e.mem.set_u32(prev, vt);
                e.mem.set_u32(prev + 4, 1);
                e.mem.set_u32(FOG_DEFAULT_SLOT, prev);
            }
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_a120, fog_property::shutdown_default()))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            init_fog_globals(e);
            e.register(FAKE_DELETE_THIS, |_, _| Ret::default());
            if c.word(0) != 0 {
                let vt = e.mem.alloc(0x10);
                e.mem.set_u32(vt + 4, FAKE_DELETE_THIS);
                let held = e.mem.alloc(0x2c);
                e.mem.set_u32(held, vt);
                e.mem.set_u32(held + 4, c.word(0));
                e.mem.set_u32(FOG_DEFAULT_SLOT, held);
            }
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_9f60,
        fog_property::create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, PROPERTY_COPY_MEMBERS, 0x00b5_7ea0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        init_fog_globals(e);
        e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(PROPERTY_COPY_MEMBERS, |_, _| Ret::default());
        let this = e.mem.alloc(0x2c);
        e.mem.set_u32(this + 0x0c, u32::from(c.word(0) != 0));
        e.mem.set_u16(this + 0x18, 5);
        e.mem.set_u32(
            this + 0x1c,
            if c.word(0) == 2 {
                0x7f80_0001
            } else {
                3.0f32.to_bits()
            },
        );
        e.mem.set_f32(this + 0x20, 0.1);
        e.mem.set_f32(this + 0x24, 0.2);
        e.mem.set_f32(this + 0x28, 0.3);
        let cloning = e.mem.alloc(0x10);
        let pmap = make_pointer_map(e, &[]);
        e.mem.set_u32(cloning, pmap);
        e.mem.set_u32(cloning + 4, pmap);
        vec![this, cloning]
    })
    .run()
    .assert_same();
}

#[test]
fn fog_property_equality_streaming_and_viewer_strings() {
    Diff::new(entry!(
        0x00a9_a030,
        fog_property::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BASE_IS_EQUAL, COLORS_DIFFER])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, c| {
        let mode = c.word(0);
        e.register_double(BASE_IS_EQUAL, move |_, _| u32::from(mode != 0).into_ret());
        e.register_double(COLORS_DIFFER, move |_, _| u32::from(mode == 6).into_ret());
        let this = e.mem.alloc(0x2c);
        let other = e.mem.alloc(0x2c);
        e.mem.set_u16(this + 0x18, 3);
        e.mem.set_f32(this + 0x1c, 2.0);
        e.mem.set_u16(other + 0x18, 0x0b);
        e.mem.set_f32(other + 0x1c, 2.0);
        match mode {
            1 => e.mem.set_u16(other + 0x18, 2),
            2 => e.mem.set_f32(other + 0x1c, 2.5),
            3 => {
                e.mem.set_u32(this + 0x1c, 0x7fc0_0000);
                e.mem.set_u32(other + 0x1c, 0x7fc0_0000);
            }
            4 => e.mem.set_u16(other + 0x18, 7),
            _ => (),
        }
        vec![this, other]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a9_a150, fog_property::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0x0400_0002, 0x0500_0016, 0x0a00_0102])])
        .setup(|e, c| {
            object_world(e);
            register_stream_doubles(e);
            e.register(0x00a6_34e0, |_, _| 0u32.into_ret());
            e.register(0x00ff_2410, |_, _| Ret::default());
            let vt = e.mem.alloc(0x100);
            e.mem.set_u32(vt + 0x84, 0x00ff_2410);
            let this = e.mem.alloc(0x2c);
            e.mem.set_u32(this, vt);
            e.register_double(FAKE_READ, move |e, a| {
                if a[2] == 2 {
                    e.mem.set_u16(a[1], 0x001a);
                } else if a[2] == 4 {
                    if a[1] == this + 0x1c {
                        e.mem.set_f32(a[1], 4.5);
                    } else {
                        e.mem.set_u32(a[1], 0);
                    }
                }
                a[2].into_ret()
            });
            let stream = make_stream(e, c.word(0), FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            e.mem.set_u16(stream + 0x288, 0x001a);
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a9_a230, fog_property::save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[PROPERTY_SAVE_BINARY])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            register_stream_doubles(e);
            e.register(PROPERTY_SAVE_BINARY, |_, _| Ret::default());
            e.register(FAKE_WRITE, |_, a| a[2].into_ret());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            let this = e.mem.alloc(0x2c);
            e.mem.set_u16(this + 0x18, 5);
            e.mem.set_f32(this + 0x1c, 1.75);
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_a2a0,
        fog_property::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, STRINGS_SET_AT])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 5])])
    .setup(|e, c| {
        init_fog_globals(e);
        all_viewer_doubles(e);
        e.map(0x010a_0000, 0x1000);
        e.mem.write(TEXT_FUNCTION, b"Function\0");
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(NI_SPRINTF, |_, _| Ret::default());
        e.register(COLOR_GET_VIEWER_STRING, |_, _| 0x6b00_0005u32.into_ret());
        let this = e.mem.alloc(0x2c);
        e.mem.set_u16(this + 0x18, c.word(0) as u16);
        e.mem.set_f32(this + 0x1c, 0.5);
        let strings = make_viewer_strings(e, 8, 4);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
