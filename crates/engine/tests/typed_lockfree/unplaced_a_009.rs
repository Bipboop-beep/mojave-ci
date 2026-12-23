//! Differential test for `lockfree::unplaced_a_009` (batch `unplaced-a-009`).

use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::lockfree::layout::LockFreeMap;
use engine_typed::lockfree::{unplaced_a_009, LOCKFREE};

#[test]
fn copy_key_direct_returns_key_unchanged() {
    Diff::new(entry!(
        0x0066_5f10,
        unplaced_a_009::copy_key_direct(Ptr<LockFreeMap>, u32) -> u32
    ))
    .family(&LOCKFREE)
    .inputs(&[Input::Word])
    .setup(|e, case| {
        let this = e.mem.alloc(0x28);
        e.mem.write(this, &[0x6b; 0x28]);
        vec![this, case.word(0)]
    })
    .run()
    .assert_same();
}
