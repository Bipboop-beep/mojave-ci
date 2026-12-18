//! Differential tests for `NiLinesData` (`00a8a730`..`00a8a9b0`).

use super::math_world::{
    all_viewer_doubles, make_rtti, make_stream, make_viewer_strings, object_world,
    FAKE_STREAM_REG_OBJ,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{lines_data, NIMAIN};

const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const GEOM_DATA_DESTRUCT: u32 = 0x00a6_7c70;
const GEOM_DATA_LOAD: u32 = 0x00a6_7ea0;
const GEOM_DATA_SAVE: u32 = 0x00a6_8520;
const NOTHING_STUB: u32 = 0x00a8_9af0;
const BOUNDS_DIFFER: u32 = 0x00a9_26b0;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const STREAM_GET_OBJECT: u32 = 0x00a6_3430;
const FAKE_READ: u32 = 0x00ff_2880;
const FAKE_WRITE: u32 = 0x00ff_2884;
const FAKE_SAVE_LINK: u32 = 0x00ff_2888;
const FAKE_RTTI: u32 = 0x00ff_288c;

fn make_lines_data(e: &mut Engine, vt: u32, flags: Option<&[u8]>, count: u16) -> u32 {
    let this = e.mem.alloc(0x44);
    e.mem.set_u32(this, vt);
    e.mem.set_u16(this + 8, count);
    if let Some(bytes) = flags {
        let block = e.mem.alloc((bytes.len() as u32).max(4));
        e.mem.write(block, bytes);
        e.mem.set_u32(this + 0x40, block);
    }
    this
}

#[test]
fn lines_data_all_eight_functions() {
    Diff::new(entry!(0x00a8_a7b0, lines_data::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a8_a730,
        lines_data::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BOUNDS_DIFFER])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        object_world(e);
        let rtti = make_rtti(e, b"NiLinesData", 0);
        e.register_double(FAKE_RTTI, move |_, _| rtti.into_ret());
        e.register(BOUNDS_DIFFER, |_, _| 0u32.into_ret());
        let vt = e.mem.alloc(0x20);
        e.mem.set_u32(vt + 8, FAKE_RTTI);
        let (a, b) = match c.word(0) {
            0 => (
                make_lines_data(e, vt, Some(&[1, 0, 1]), 3),
                make_lines_data(e, vt, Some(&[1, 0, 1]), 2),
            ),
            1 => (
                make_lines_data(e, vt, Some(&[1, 0, 1]), 3),
                make_lines_data(e, vt, None, 3),
            ),
            2 => (
                make_lines_data(e, vt, None, 3),
                make_lines_data(e, vt, Some(&[1, 0, 1]), 3),
            ),
            3 => (
                make_lines_data(e, vt, None, 3),
                make_lines_data(e, vt, None, 3),
            ),
            4 => (
                make_lines_data(e, vt, Some(&[1, 0, 1]), 3),
                make_lines_data(e, vt, Some(&[1, 1, 1]), 3),
            ),
            _ => (
                make_lines_data(e, vt, Some(&[1, 0, 1]), 3),
                make_lines_data(e, vt, Some(&[1, 0, 1]), 3),
            ),
        };
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_a7c0,
        lines_data::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_FREE, GEOM_DATA_DESTRUCT, NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        e.register(NI_FREE, |_, _| Ret::default());
        e.register(GEOM_DATA_DESTRUCT, |_, _| Ret::default());
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        let this = make_lines_data(e, 0, Some(&[1, 0]), 2);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a8_a800, lines_data::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[GEOM_DATA_LOAD, NI_ALLOC])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            e.register(GEOM_DATA_LOAD, |_, _| Ret::default());
            e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
            e.register(FAKE_READ, |e, a| {
                for i in 0..a[2] {
                    e.mem.set_u8(a[1] + i, (i & 1) as u8);
                }
                a[2].into_ret()
            });
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            let this = make_lines_data(e, 0, None, 4);
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a8_a850, lines_data::save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[GEOM_DATA_SAVE])
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            e.register(GEOM_DATA_SAVE, |_, _| Ret::default());
            e.register(FAKE_WRITE, |_, a| a[2].into_ret());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            let this = make_lines_data(e, 0, Some(&[1, 0, 1, 1]), 4);
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a8_a890,
        lines_data::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[STRINGS_SET_AT, 0x00aa_1070])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        object_world(e);
        all_viewer_doubles(e);
        let this = make_lines_data(e, 0, Some(&[1]), 1);
        let strings = make_viewer_strings(e, 16, 4);
        vec![this, strings]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a8_a9a0, lines_data::link_object(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NOTHING_STUB])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0x0a03_0006, 0x0a03_0007])])
        .setup(|e, c| {
            object_world(e);
            let linked = e.mem.alloc(0x10);
            e.register_double(STREAM_GET_OBJECT, move |_, _| linked.into_ret());
            let stream = make_stream(e, c.word(0), FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![e.mem.alloc(0x44), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a8_a9b0,
        lines_data::register_streamables(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_world(e);
        let ok = c.word(0);
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        e.register_double(FAKE_STREAM_REG_OBJ, move |_, _| ok.into_ret());
        vec![e.mem.alloc(0x44), stream]
    })
    .run()
    .assert_same();
}
