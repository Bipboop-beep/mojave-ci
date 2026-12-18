//! Differential tests for `NiDepthStencilBuffer` (`gamebryo-024`, 2 functions).

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::nimain::{depth_stencil_buffer, NIMAIN};

const BASE_DESTRUCTOR: u32 = 0x00a8_f1c0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;

#[test]
fn depth_stencil_buffer_rtti_and_destructor() {
    Diff::new(entry!(0x00a9_fe50, depth_stencil_buffer::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_fe60,
        depth_stencil_buffer::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BASE_DESTRUCTOR, NI_SIZED_DELETE])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        e.register(BASE_DESTRUCTOR, |_, _| Ret::default());
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        vec![e.mem.alloc(0x14), c.word(0)]
    })
    .run()
    .assert_same();
}
