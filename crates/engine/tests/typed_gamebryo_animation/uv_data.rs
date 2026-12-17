//! Differential tests for `engine_typed::animation::uv_data` (`NiUVData`).

use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::animation::uv_data::{self, NiUVData};
use engine_typed::animation::ANIMATION;

const ROUNDING_BY_THREAD: &[u16] = &[0x007f, 0x027f, 0x047f, 0x087f, 0x0c7f];
const OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const OPERATOR_NEW: u32 = 0x00aa_13e0;

#[test]
fn uv_data_construct_initializes_defaults_and_vtable() {
    Diff::new(entry!(
        0x00a4_4f90,
        uv_data::construct(Ptr<NiUVData>) -> Ptr<NiUVData>
    ))
    .family(&ANIMATION)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        e.register(OBJECT_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0] + 4, 0);
            a[0].into_ret()
        });
        let this = e.new_object::<NiUVData>();
        let fill = if case.word(0) == 1 { 0xaa } else { 0x55 };
        e.mem.write(this.addr(), &[fill; 0x4c]);
        vec![this.addr()]
    })
    .run()
    .assert_same();
}

#[test]
fn uv_data_create_object_allocates_or_returns_null() {
    Diff::new(entry!(
        0x00a4_4ff0,
        uv_data::create_object() -> Ptr<NiUVData>
    ))
    .family(&ANIMATION)
    .goes_by_address(&[OPERATOR_NEW])
    .inputs(&[Input::Flag])
    .setup(|e, case| {
        let succeeds = case.word(0) == 1;
        e.register_double(OPERATOR_NEW, move |e, a| {
            if succeeds {
                let block = e.mem.alloc(a[0]);
                e.mem.write(block, &vec![0xcc; a[0] as usize]);
                block.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register(OBJECT_CONSTRUCT, |e, a| {
            e.mem.set_u32(a[0] + 4, 0);
            a[0].into_ret()
        });
        vec![]
    })
    .run()
    .assert_same();
}
