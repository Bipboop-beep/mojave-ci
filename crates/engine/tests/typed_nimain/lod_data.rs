//! Differential tests for `NiLODData` (`00aa09e0`, `00aa09f0`).

use super::math_world::object_world;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{lod_data, NIMAIN};

const NI_SIZED_DELETE: u32 = 0x00aa_1460;

#[test]
fn lod_data_rtti_and_deleting_destructor() {
    Diff::new(entry!(0x00aa_09e0, lod_data::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00aa_09f0,
        lod_data::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        object_world(e);
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        vec![e.mem.alloc(0x10), c.word(0)]
    })
    .run()
    .assert_same();
}
