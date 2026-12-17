//! Differential tests for `NiGeometryGroupManager` (`00a7f840`).

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{geometry_group_manager, NIMAIN};

const MANAGER_SINGLETON: u32 = 0x011f_4ab4;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;

#[test]
fn geometry_group_manager_scalar_deleting_destructor() {
    Diff::new(entry!(
        0x00a7_f840,
        geometry_group_manager::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        e.map(0x011f_4000, 0x1000);
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(MANAGER_SINGLETON, this);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}
