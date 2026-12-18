//! Differential tests for `NiShadeProperty` (`gamebryo-033`, 2 functions).

use super::math_world::{all_viewer_doubles, make_viewer_strings, object_world};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{shade_property, NIMAIN};

const NI_NEW: u32 = 0x00aa_13e0;
const NI_ALLOC: u32 = 0x00aa_1070;
const PROPERTY_COPY_MEMBERS: u32 = 0x00a5_d7a0;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const SHADE_PROPERTY_RTTI_NAME: u32 = 0x011f_5ae0;

#[test]
fn shade_property_create_clone_and_viewer_strings() {
    Diff::new(entry!(
        0x00a8_1480,
        shade_property::create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, PROPERTY_COPY_MEMBERS])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, c| {
        object_world(e);
        e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(PROPERTY_COPY_MEMBERS, |_, _| Ret::default());
        let this = e.mem.alloc(0x20);
        e.mem.set_u16(this + 0x18, c.word(0) as u16);
        vec![this, 0x55]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_1600,
        shade_property::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, STRINGS_SET_AT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        object_world(e);
        all_viewer_doubles(e);
        let name = e.mem.alloc(24);
        e.mem.write(name, b"NiShadeProperty\0");
        e.mem.set_u32(SHADE_PROPERTY_RTTI_NAME, name);
        let this = e.mem.alloc(0x20);
        e.mem.set_u16(this + 0x18, c.word(0) as u16);
        let strings = make_viewer_strings(e, 8, 4);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
