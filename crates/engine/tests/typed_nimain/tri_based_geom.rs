//! Differential tests for `NiTriBasedGeom` (`00a89720`, `00a89780`, `00a89790`, `00a897c0`).

use super::math_world::{all_viewer_doubles, make_viewer_strings, object_world};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{tri_based_geom, NIMAIN};

const AV_CONSTRUCT: u32 = 0x00a5_aa20;
const AV_DESTRUCT: u32 = 0x00a5_a390;
const STATE_CONSTRUCT: u32 = 0x00a8_9ab0;
const STATE_DESTRUCT: u32 = 0x00a8_9890;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const ARRAY_SET_AT: u32 = 0x0096_ae90;

#[test]
fn tri_based_geom_lifecycle_rtti_and_viewer_strings() {
    Diff::new(entry!(0x00a8_9780, tri_based_geom::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(0x00a8_9720, tri_based_geom::construct(Ptr, Ptr) -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[AV_CONSTRUCT, STATE_CONSTRUCT])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            object_world(e);
            e.register(AV_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(STATE_CONSTRUCT, |_, a| a[0].into_ret());
            let this = e.mem.alloc(0xc4);
            let data = if c.word(0) != 0 {
                let d = e.mem.alloc(0x44);
                e.mem.set_u32(d + 4, 1);
                d
            } else {
                0
            };
            vec![this, data]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a8_9790,
        tri_based_geom::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[AV_DESTRUCT, STATE_DESTRUCT, NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        object_world(e);
        e.register(AV_DESTRUCT, |_, _| Ret::default());
        e.register(STATE_DESTRUCT, |_, _| Ret::default());
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        vec![e.mem.alloc(0xc4), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_97c0,
        tri_based_geom::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[ARRAY_SET_AT, NI_ALLOC])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[1, 10])])
    .setup(|e, c| {
        object_world(e);
        all_viewer_doubles(e);
        let this = e.mem.alloc(0xc4);
        let strings = make_viewer_strings(e, c.word(0) as u16, 4);
        vec![this, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
