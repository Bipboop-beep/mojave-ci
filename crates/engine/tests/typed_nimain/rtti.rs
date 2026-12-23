//! Differential tests for `NiRTTI` (`gamebryo-031`, 1 function).

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{rtti, NIMAIN};

#[test]
fn rtti_construct() {
    Diff::new(entry!(0x00a7_b610, rtti::construct(Ptr, u32, u32) -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 0x0105_1234]), Input::Of(&[0, 0x011f_4418])])
        .setup(|e, c| {
            let this = e.mem.alloc(8);
            e.mem.set_u32(this, 0xdead_beef);
            e.mem.set_u32(this + 4, 0xcafe_babe);
            vec![this, c.word(0), c.word(1)]
        })
        .run()
        .assert_same();
}
