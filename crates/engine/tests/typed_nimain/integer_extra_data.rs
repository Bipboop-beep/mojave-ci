//! Differential tests for `NiIntegerExtraData` (`00a99c80`, `00a99d70`).

use super::math_world::{all_viewer_doubles, make_pointer_map, make_viewer_strings, object_world};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{integer_extra_data, NIMAIN};

const NI_NEW: u32 = 0x00aa_13e0;
const CLONE_MAP_SET_AT: u32 = 0x00b5_7ea0;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

#[test]
fn integer_extra_data_clone_and_viewer_strings() {
    Diff::new(entry!(
        0x00a9_9c80,
        integer_extra_data::create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, CLONE_MAP_SET_AT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .expect_stops(|c| c.word(0) == 0)
    .setup(|e, c| {
        object_world(e);
        e.register(CLONE_MAP_SET_AT, |_, _| Ret::default());
        let ok = c.word(0) != 0;
        e.register_double(NI_NEW, move |e, a| {
            if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
        });
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this + 0x0c, 0xdead_beef);
        let cloning = e.mem.alloc(0x10);
        let map = make_pointer_map(e, &[]);
        e.mem.set_u32(cloning, map);
        vec![this, cloning]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_9d70,
        integer_extra_data::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[STRINGS_SET_AT, 0x00aa_1070])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        object_world(e);
        all_viewer_doubles(e);
        let this = e.mem.alloc(0x10);
        e.mem
            .set_u32(this + 0x0c, if c.word(0) == 0 { 42 } else { 0xffff_fffe });
        let strings = make_viewer_strings(e, if c.word(0) == 0 { 8 } else { 1 }, 3);
        vec![this, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
