//! Differential tests for `NiBound::GetViewerString` (`gamebryo-024`, 1 function).

use super::math_world::{object_viewer_doubles, ROUNDING_BY_THREAD};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::nimain::{bound, NIMAIN};

const NI_ALLOC: u32 = 0x00aa_1070;

#[test]
fn bound_get_viewer_string() {
    Diff::new(entry!(0x00a7_fb20, bound::get_viewer_string(Ptr, Ptr) -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[NI_ALLOC])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            object_viewer_doubles(e);
            let name = e.mem.alloc(16);
            e.mem.set_cstr(name, b"m_kBound");
            let this = e.mem.alloc(0x10);
            if c.word(0) == 0 {
                e.mem.set_f32(this, 1.25);
                e.mem.set_f32(this + 4, -2.5);
                e.mem.set_f32(this + 8, 3.75);
                e.mem.set_f32(this + 0x0c, 4.5);
            } else {
                e.mem.set_u32(this, 0x7f80_0001);
                e.mem.set_f32(this + 4, 0.0);
                e.mem.set_f32(this + 8, -0.0);
                e.mem.set_f32(this + 0x0c, f32::INFINITY);
            }
            vec![this, name]
        })
        .run()
        .assert_same();
}
