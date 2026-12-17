//! Differential test for `NiFrustum::GetViewerString` (`00a71bc0`).

use super::math_world::ROUNDING_BY_THREAD;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::nimain::{frustum, NIMAIN};

const NI_ALLOC: u32 = 0x00aa_1070;
const NI_SPRINTF: u32 = 0x00a3_05b0;

#[test]
fn frustum_get_viewer_string() {
    Diff::new(entry!(
        0x00a7_1bc0,
        frustum::get_viewer_string(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(NI_SPRINTF, |_, _| Ret::default());
        let name = e.mem.alloc(8);
        e.mem.write(name, b"View\0");
        let this = e.mem.alloc(0x1c);
        for (i, v) in [-1.0f32, 1.0, 0.5, -0.5, 0.25, 1000.0].iter().enumerate() {
            e.mem.set_f32(this + 4 * i as u32, *v);
        }
        if c.word(0) != 0 {
            e.mem.set_u32(this + 0x10, 0x7f80_0001);
        }
        e.mem.set_u8(this + 0x18, c.word(0) as u8);
        vec![this, name]
    })
    .run()
    .assert_same();
}
