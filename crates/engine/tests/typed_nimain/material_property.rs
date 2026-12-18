//! Differential tests for `NiMaterialProperty` (`00a755f0`..`00a75a70`).

use super::math_world::{object_viewer_doubles, object_world};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{material_property, NIMAIN};

const MATERIAL_PROPERTY_SLOT: u32 = 0x011f_4a64;
const MATERIAL_PROPERTY_RTTI: u32 = 0x011f_4a5c;
const MATERIAL_COUNTER: u32 = 0x011a_a070;
const MATERIAL_FLOAT: u32 = 0x0101_e570;
const MATERIAL_LISTENER: u32 = 0x011f_4748;

const PROPERTY_COPY_MEMBERS: u32 = 0x00a5_d7a0;
const BASE_SAVE_BINARY: u32 = 0x00a5_d7b0;
const BASE_IS_EQUAL: u32 = 0x00a6_2140;
const CLONE_MAP_SET_AT: u32 = 0x00b5_7ea0;
const COLOR_LOAD_BINARY: u32 = 0x00a5_9be0;
const COLOR_SAVE_BINARY: u32 = 0x00a6_9780;
const COLOR_VIEWER_STRING: u32 = 0x00a6_96c0;
const COLOR_DIFFERS: u32 = 0x0043_9090;
const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const STREAM_LOAD_FIXED: u32 = 0x00a6_4df0;
const STREAM_LOAD_CSTR: u32 = 0x00a6_4ea0;
const STREAM_READ_MULTI: u32 = 0x00a6_4670;
const STREAM_READ_LINK: u32 = 0x00a6_45b0;
const ALLOCATE: u32 = 0x00aa_13e0;
const NI_FREE: u32 = 0x00aa_10f0;
const SIZED_DELETE: u32 = 0x00aa_1460;
const STREAM_GET_GROUP: u32 = 0x00a6_34e0;

const FAKE_LISTENER_NOTIFY: u32 = 0x00ff_2980;
const FAKE_DELETE_THIS: u32 = 0x00ff_2984;
const FAKE_READ: u32 = 0x00ff_2988;
const FAKE_WRITE: u32 = 0x00ff_298c;

#[test]
fn material_property_rtti_construct_create_and_defaults() {
    Diff::new(entry!(0x00a7_56c0, material_property::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[])
        .setup(|_, _| vec![])
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_5650, material_property::construct(Ptr) -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[
            0x4120_0000, // 10.0f32
            0x7f80_0001, // signalling NaN quieted
        ])])
        .setup(|e, c| {
            object_world(e);
            e.map(0x011a_a000, 0x1000);
            e.map(0x0101_e000, 0x1000);
            e.mem.set_u32(MATERIAL_COUNTER, 5);
            e.mem.set_u32(MATERIAL_FLOAT, c.word(0));
            let this = e.mem.alloc(0x4c);
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_56d0, material_property::create_object() -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[ALLOCATE])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            object_world(e);
            e.map(0x011a_a000, 0x1000);
            e.map(0x0101_e000, 0x1000);
            e.mem.set_f32(MATERIAL_FLOAT, 10.0);
            let ok = c.word(0);
            e.register_double(ALLOCATE, move |e, a| {
                if ok != 0 { e.mem.alloc(a[0]) } else { 0 }.into_ret()
            });
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_59e0, material_property::create_default()))
        .family(&NIMAIN)
        .goes_by_address(&[ALLOCATE])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            object_world(e);
            e.map(0x011a_a000, 0x1000);
            e.map(0x0101_e000, 0x1000);
            e.mem.set_f32(MATERIAL_FLOAT, 10.0);
            let vt = e.mem.alloc(0x10);
            e.mem.set_u32(vt + 4, FAKE_DELETE_THIS);
            e.register(FAKE_DELETE_THIS, |_, _| Ret::default());
            let old = e.mem.alloc(0x4c);
            e.mem.set_u32(old, vt);
            e.mem.set_u32(old + 4, 1);
            e.mem
                .set_u32(MATERIAL_PROPERTY_SLOT, if c.word(0) == 2 { old } else { 0 });
            let alloc_ok = c.word(0) != 0;
            e.register_double(ALLOCATE, move |e, a| {
                if alloc_ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
            });
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_5a40, material_property::release_default()))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            object_world(e);
            let vt = e.mem.alloc(0x10);
            e.mem.set_u32(vt + 4, FAKE_DELETE_THIS);
            e.register(FAKE_DELETE_THIS, |_, _| Ret::default());
            if c.word(0) == 0 {
                e.mem.set_u32(MATERIAL_PROPERTY_SLOT, 0);
            } else {
                let held = e.mem.alloc(0x4c);
                e.mem.set_u32(held, vt);
                e.mem.set_u32(held + 4, c.word(0));
                e.mem.set_u32(MATERIAL_PROPERTY_SLOT, held);
            }
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn material_property_copy_clone_and_delete() {
    Diff::new(entry!(
        0x00a7_55f0,
        material_property::copy_members(Ptr, Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[PROPERTY_COPY_MEMBERS])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0x3fc0_0000, 0x7f80_0001])])
    .setup(|e, c| {
        e.register(PROPERTY_COPY_MEMBERS, |_, _| Ret::default());
        let this = e.mem.alloc(0x4c);
        let clone = e.mem.alloc(0x4c);
        let proc = e.mem.alloc(0x10);
        for off in (0x1cu32..=0x34).step_by(4) {
            e.mem.set_u32(this + off, 0x100 + off);
        }
        e.mem.set_u32(this + 0x38, c.word(0));
        e.mem.set_f32(this + 0x3c, 0.75);
        e.mem.set_f32(this + 0x40, 2.25);
        vec![this, clone, proc]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_56f0,
        material_property::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_FREE, SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        object_world(e);
        let lvt = e.mem.alloc(0x100);
        e.mem.set_u32(lvt + 0xf4, FAKE_LISTENER_NOTIFY);
        e.register(FAKE_LISTENER_NOTIFY, |_, _| Ret::default());
        let listener = e.mem.alloc(8);
        e.mem.set_u32(listener, lvt);
        e.mem
            .set_u32(MATERIAL_LISTENER, if c.word(0) != 0 { listener } else { 0 });
        e.register(NI_FREE, |_, _| Ret::default());
        e.register(SIZED_DELETE, |_, _| Ret::default());
        let this = e.mem.alloc(0x4c);
        vec![this, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_5730,
        material_property::create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[ALLOCATE, CLONE_MAP_SET_AT, PROPERTY_COPY_MEMBERS])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .expect_stops(|c| c.word(0) == 1)
    .setup(|e, c| {
        object_world(e);
        e.map(0x011a_a000, 0x1000);
        e.map(0x0101_e000, 0x1000);
        e.mem.set_f32(MATERIAL_FLOAT, 10.0);
        e.register(CLONE_MAP_SET_AT, |_, _| Ret::default());
        e.register(PROPERTY_COPY_MEMBERS, |_, _| Ret::default());
        let alloc_ok = c.word(0) == 2;
        e.register_double(ALLOCATE, move |e, a| {
            if alloc_ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
        });
        let this = e.mem.alloc(0x4c);
        e.mem
            .set_u32(this + 0xc, if c.word(0) == 0 { 0 } else { 0x4444_0000 });
        let proc = e.mem.alloc(0x10);
        e.mem.set_u32(proc, 0x6666_0000);
        vec![this, proc]
    })
    .run()
    .assert_same();
}

#[test]
fn material_property_stream_equality_and_viewer_strings() {
    Diff::new(entry!(
        0x00a7_5790,
        material_property::load_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0x19, 0x1a, 0x20])])
    .setup(|e, c| {
        object_world(e);
        e.register(STREAM_LOAD_FIXED, |_, _| Ret::default());
        e.register(STREAM_LOAD_CSTR, |_, _| Ret::default());
        e.register(STREAM_READ_MULTI, |_, _| Ret::default());
        e.register(STREAM_READ_LINK, |_, _| Ret::default());
        e.register(STREAM_GET_GROUP, |_, _| 0u32.into_ret());
        e.register(COLOR_LOAD_BINARY, |_, _| Ret::default());
        e.register(FAKE_READ, |e, a| {
            e.mem.set_u32(a[1], 0x3f80_0000);
            a[2].into_ret()
        });
        let vt = e.mem.alloc(0x90);
        e.mem.set_u32(vt + 0x84, 0x00ff_2990);
        e.register(0x00ff_2990, |_, _| Ret::default());
        let this = e.mem.alloc(0x4c);
        e.mem.set_u32(this, vt);
        let stream = e.mem.alloc(0x5c4);
        let input = e.mem.alloc(0x10);
        e.mem.set_u32(input + 4, 8);
        e.mem.set_u32(input + 8, FAKE_READ);
        e.mem.set_u32(stream + 4, c.word(0));
        e.mem.set_u32(stream + 0xd8, 0x0a00_0102);
        e.mem.set_u32(stream + 0x24c, input);
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_58c0,
        material_property::save_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BASE_SAVE_BINARY])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        e.register(BASE_SAVE_BINARY, |_, _| Ret::default());
        e.register(COLOR_SAVE_BINARY, |_, _| Ret::default());
        e.register(FAKE_WRITE, |_, a| a[2].into_ret());
        let this = e.mem.alloc(0x4c);
        e.mem.set_f32(this + 0x38, 12.0);
        e.mem.set_f32(this + 0x3c, 0.5);
        e.mem.set_f32(this + 0x40, 1.5);
        let stream = e.mem.alloc(0x260);
        let output = e.mem.alloc(0x10);
        e.mem.set_u32(output + 4, 20);
        e.mem.set_u32(output + 0xc, FAKE_WRITE);
        e.mem.set_u32(stream + 0x250, output);
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_5960,
        material_property::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BASE_IS_EQUAL, COLOR_DIFFERS])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        let mode = c.word(0);
        e.register_double(BASE_IS_EQUAL, move |_, _| u32::from(mode != 0).into_ret());
        let this = e.mem.alloc(0x4c);
        let other = e.mem.alloc(0x4c);
        e.register_double(COLOR_DIFFERS, move |_, a| {
            let diff = (mode == 1 && a[0] == this + 0x1c) || (mode == 2 && a[0] == this + 0x28);
            u32::from(diff).into_ret()
        });
        e.mem.set_u32(this + 0x34, 7);
        e.mem.set_u32(other + 0x34, if mode == 3 { 8 } else { 7 });
        for off in [0x38u32, 0x3c, 0x40] {
            e.mem.set_f32(this + off, 1.25);
            e.mem.set_f32(other + off, 1.25);
        }
        if mode == 4 {
            e.mem.set_f32(other + 0x3c, 2.5);
        } else if mode == 5 {
            e.mem.set_u32(this + 0x40, f32::NAN.to_bits());
            e.mem.set_u32(other + 0x40, f32::NAN.to_bits());
        }
        vec![this, other]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_5a70,
        material_property::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[STRINGS_SET_AT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        object_world(e);
        e.mem.set_u32(MATERIAL_PROPERTY_RTTI, 0x5151_0003);
        object_viewer_doubles(e);
        e.register(COLOR_VIEWER_STRING, |_, a| (a[0] ^ a[1]).into_ret());
        e.register(VIEWER_STRING_FLOAT, |_, a| (a[0] ^ a[1]).into_ret());
        let this = e.mem.alloc(0x4c);
        e.mem
            .set_u32(this + 0x34, if c.word(0) == 0 { 0 } else { 0x7777_0000 });
        e.mem.set_u32(this + 0x38, 0x7f80_0001);
        e.mem.set_f32(this + 0x3c, 0.5);
        e.mem.set_f32(this + 0x40, 2.0);
        let strings = e.mem.alloc(0x10);
        e.mem.set_u16(strings + 8, 2);
        e.mem.set_u16(strings + 0xa, 0);
        e.mem.set_u16(strings + 0xe, 4);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
