//! Differential tests for `NiTriBasedGeomData` (`00a8a970`..`00a8aab0`).

use super::math_world::{
    all_viewer_doubles, make_rtti, make_stream, make_viewer_strings, object_world,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{tri_based_geom_data, NIMAIN};

const GEOM_DATA_DESTRUCT: u32 = 0x00a6_7c70;
const GEOM_DATA_LOAD: u32 = 0x00a6_7ea0;
const GEOM_DATA_SAVE: u32 = 0x00a6_8520;
const BOUND_UNEQUAL: u32 = 0x00a9_26b0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const NI_ALLOC: u32 = 0x00aa_1070;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const FAKE_RTTI: u32 = 0x00ff_3160;
const FAKE_READ: u32 = 0x00ff_3164;
const FAKE_WRITE: u32 = 0x00ff_3168;
const FAKE_SAVE_LINK: u32 = 0x00ff_316c;

#[test]
fn tri_based_geom_data_all_functions() {
    Diff::new(entry!(0x00a8_a9f0, tri_based_geom_data::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(0x00a8_a970, tri_based_geom_data::construct(Ptr) -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            let this = e.mem.alloc(0x44);
            e.mem.set_u32(this + 0x40, 0xffff_ffff);
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a8_a9c0,
        tri_based_geom_data::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BOUND_UNEQUAL])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        object_world(e);
        e.register(BOUND_UNEQUAL, |_, _| 0u32.into_ret());
        let rtti = make_rtti(e, b"NiTriBasedGeomData", 0);
        e.register_double(FAKE_RTTI, move |_, _| rtti.into_ret());
        let vt = e.mem.alloc(0x10);
        e.mem.set_u32(vt + 8, FAKE_RTTI);
        let a = e.mem.alloc(0x44);
        let b = e.mem.alloc(0x44);
        e.mem.set_u32(a, vt);
        e.mem.set_u32(b, vt);
        e.mem.set_u16(a + 0x40, 12);
        e.mem
            .set_u16(b + 0x40, if c.word(0) == 2 { 13 } else { 12 });
        if c.word(0) == 0 {
            e.mem.set_u16(a + 8, 5);
        }
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_aa00,
        tri_based_geom_data::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[GEOM_DATA_DESTRUCT, NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        e.register(GEOM_DATA_DESTRUCT, |_, _| Ret::default());
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        vec![e.mem.alloc(0x44), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_aa30,
        tri_based_geom_data::load_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[GEOM_DATA_LOAD])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        e.register(GEOM_DATA_LOAD, |_, _| Ret::default());
        e.register(FAKE_READ, |e, a| {
            e.mem.set_u16(a[1], 0x1234);
            2u32.into_ret()
        });
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![e.mem.alloc(0x44), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_aa70,
        tri_based_geom_data::save_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[GEOM_DATA_SAVE])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        e.register(GEOM_DATA_SAVE, |_, _| Ret::default());
        e.register(FAKE_WRITE, |_, _| 2u32.into_ret());
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        let this = e.mem.alloc(0x44);
        e.mem.set_u16(this + 0x40, 0x0567);
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_aab0,
        tri_based_geom_data::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[ARRAY_SET_AT, NI_ALLOC])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        object_world(e);
        all_viewer_doubles(e);
        let this = e.mem.alloc(0x44);
        e.mem.set_u16(this + 0x40, 42);
        let strings = make_viewer_strings(e, 1, 4);
        vec![this, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
