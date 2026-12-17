//! Differential tests for `NiMaterialLibrary` (`00a8ff10`).

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{material_library, NIMAIN};

const DESTRUCTOR_BODY: u32 = 0x00a8_fdb0;
const SIZED_DELETE: u32 = 0x00aa_1460;

#[test]
fn material_library_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00a8_ff10,
        material_library::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[DESTRUCTOR_BODY, SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        e.register(DESTRUCTOR_BODY, |_, _| Ret::default());
        e.register(SIZED_DELETE, |_, _| Ret::default());
        let this = e.mem.alloc(0x10);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}
