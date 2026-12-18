//! Differential tests for `NiColor` and `NiColorA` (`gamebryo-024`, 6 functions).

use super::math_world::{make_stream, object_viewer_doubles, ROUNDING_BY_THREAD};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::nimain::{color, NIMAIN};

const NI_ALLOC: u32 = 0x00aa_1070;
const FAKE_READ: u32 = 0x00ff_6510;
const FAKE_WRITE: u32 = 0x00ff_6514;
const FAKE_SAVE_LINK: u32 = 0x00ff_6518;

#[test]
fn color_and_color_a_streaming_and_viewer_strings() {
    Diff::new(entry!(0x00a5_9be0, color::color_load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .setup(|e, _| {
            e.register(FAKE_READ, |e, a| {
                e.mem.set_f32(a[1], 0.25);
                a[2].into_ret()
            });
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![e.mem.alloc(0x0c), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a6_9780, color::color_save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .setup(|e, _| {
            e.register(FAKE_WRITE, |_, a| a[2].into_ret());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            let this = e.mem.alloc(0x0c);
            e.mem.set_f32(this, 0.1);
            e.mem.set_f32(this + 4, 0.2);
            e.mem.set_f32(this + 8, 0.3);
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a6_9800, color::color_a_load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .setup(|e, _| {
            e.register(FAKE_READ, |e, a| {
                e.mem.set_f32(a[1], 0.75);
                a[2].into_ret()
            });
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![e.mem.alloc(0x10), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a6_98a0, color::color_a_save_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .setup(|e, _| {
            e.register(FAKE_WRITE, |_, a| a[2].into_ret());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            let this = e.mem.alloc(0x10);
            e.mem.set_f32(this, 0.1);
            e.mem.set_f32(this + 4, 0.2);
            e.mem.set_f32(this + 8, 0.3);
            e.mem.set_f32(this + 0x0c, 1.0);
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a6_96c0,
        color::color_get_viewer_string(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_viewer_doubles(e);
        let name = e.mem.alloc(16);
        e.mem.set_cstr(name, b"m_kColor");
        let this = e.mem.alloc(0x0c);
        e.mem.set_u32(
            this,
            if c.word(0) == 0 {
                0x3f00_0000
            } else {
                0x7f80_0001
            },
        );
        e.mem.set_f32(this + 4, 0.25);
        e.mem.set_f32(this + 8, 0.75);
        vec![this, name]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_9720,
        color::color_a_get_viewer_string(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_viewer_doubles(e);
        let name = e.mem.alloc(16);
        e.mem.set_cstr(name, b"m_kColorA");
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(
            this,
            if c.word(0) == 0 {
                0x3f00_0000
            } else {
                0x7f80_0001
            },
        );
        e.mem.set_f32(this + 4, 0.25);
        e.mem.set_f32(this + 8, 0.75);
        e.mem.set_f32(this + 0x0c, 1.0);
        vec![this, name]
    })
    .run()
    .assert_same();
}
