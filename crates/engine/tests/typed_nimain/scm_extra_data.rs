//! Differential tests for `NiSCMExtraData` (`gamebryo-031`, 2 functions).

use super::math_world::object_world;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{scm_extra_data, NIMAIN};

const NI_FREE: u32 = 0x00aa_10f0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;

#[test]
fn scm_extra_data_rtti_and_destructor() {
    Diff::new(entry!(0x00ee_89a0, scm_extra_data::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00ee_89b0,
        scm_extra_data::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_FREE, NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        object_world(e);
        e.register(NI_FREE, |_, _| Ret::default());
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        let this = e.mem.alloc(0x30);
        if c.word(1) != 0 {
            e.mem.set_u32(this + 0x24, 0x1111_0000);
            e.mem.set_u32(this + 0x28, 0x2222_0000);
            e.mem.set_u32(this + 0x2c, 0x3333_0000);
        }
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}
