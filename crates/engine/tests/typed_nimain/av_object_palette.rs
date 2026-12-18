//! Differential tests for `NiAVObjectPalette` (`00a88a70`).

use super::math_world::{all_viewer_doubles, make_viewer_strings, object_world};
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{av_object_palette, NIMAIN};

#[test]
fn av_object_palette_get_viewer_strings() {
    Diff::new(entry!(
        0x00a8_8a70,
        av_object_palette::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[0x0096_ae90, 0x00aa_1070])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        object_world(e);
        all_viewer_doubles(e);
        let this = e.mem.alloc(0x10);
        let strings = make_viewer_strings(e, 4, 2);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
