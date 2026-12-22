//! Differential tests for `NiSpecularProperty` (`gamebryo-035`, 3 functions).

use super::math_world::{make_viewer_strings, object_viewer_doubles, object_world};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{specular_property, NIMAIN};

const SPECULAR_PROPERTY_RTTI: u32 = 0x011f_5ecc;
const SPECULAR_PROPERTY_SIZE: u32 = 0x1c;
const FIELD_FLAGS: u32 = 0x18;

const NI_NEW: u32 = 0x00aa_13e0;
const OBJECT_NET_COPY_MEMBERS: u32 = 0x00a5_d7a0;
const NI_ALLOC: u32 = 0x00aa_1070;
const STRING_ARRAY_SET_AT: u32 = 0x0096_ae90;

fn setup_world(e: &mut Engine) {
    object_world(e);
    object_viewer_doubles(e);
    e.mem.set_cstr(0x5151_0200, b"NiSpecularProperty");
    e.mem.set_u32(SPECULAR_PROPERTY_RTTI, 0x5151_0200);
    e.mem.set_cstr(0x010a_0378, b"m_bSpec");
    e.register(OBJECT_NET_COPY_MEMBERS, |_, _| Ret::default());
}

#[test]
fn specular_property_get_rtti() {
    Diff::new(entry!(0x00a9_50d0, specular_property::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();
}

#[test]
fn specular_property_create_clone() {
    Diff::new(entry!(
        0x00a9_5110,
        specular_property::create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, OBJECT_NET_COPY_MEMBERS])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        if c.word(0) == 1 {
            e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
        } else {
            e.map(0, 0x40);
            e.register(NI_NEW, |_, _| 0u32.into_ret());
        }
        let this = e.mem.alloc(SPECULAR_PROPERTY_SIZE);
        e.mem.set_u16(this + FIELD_FLAGS, 0x8001);
        vec![this, 0x44]
    })
    .run()
    .assert_same();
}

#[test]
fn specular_property_get_viewer_strings() {
    Diff::new(entry!(
        0x00a9_51f0,
        specular_property::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, STRING_ARRAY_SET_AT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let prop = e.mem.alloc(SPECULAR_PROPERTY_SIZE);
        e.mem
            .set_u16(prop + FIELD_FLAGS, if c.word(0) == 1 { 3 } else { 2 });
        let cap = if c.word(1) == 1 { 1 } else { 8 };
        let strings = make_viewer_strings(e, cap, 2);
        vec![prop, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
