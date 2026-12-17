//! Differential tests for `NiTextureTransform::UpdateMatrix` (`00bc5c20`).

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{texture_transform, NIMAIN};

const REBUILD_MATRIX: u32 = 0x00a8_8cd0;

#[test]
fn texture_transform_update_matrix_rebuilds_only_when_dirty() {
    Diff::new(entry!(0x00bc_5c20, texture_transform::update_matrix(Ptr) -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[REBUILD_MATRIX])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 7])])
        .setup(|e, c| {
            e.register(REBUILD_MATRIX, |e, a| {
                e.mem.set_u8(a[0] + 0x1c, 0);
                e.mem.set_u32(a[0] + 0x20, 0x3f80_0000);
                Ret::default()
            });
            let this = e.mem.alloc(0x60);
            e.mem.set_u8(this + 0x1c, c.word(0) as u8);
            vec![this]
        })
        .run()
        .assert_same();
}
