//! Differential tests for `NiTransform` (`00a86c30`, `00a86c80`).

use super::math_world::{make_stream, register_stream_doubles, ROUNDING_BY_THREAD};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{transform, NIMAIN};

const MATRIX_EQ: u32 = 0x004d_9ae0;
const POINT_DIFFERS: u32 = 0x0043_9090;
const FAKE_READ: u32 = 0x00ff_3100;
const FAKE_WRITE: u32 = 0x00ff_3104;
const FAKE_SAVE_LINK: u32 = 0x00ff_3108;

#[test]
fn transform_not_equal_and_load_binary() {
    Diff::new(entry!(0x00a8_6c30, transform::not_equal(Ptr, Ptr) -> bool))
        .family(&NIMAIN)
        .goes_by_address(&[MATRIX_EQ, POINT_DIFFERS])
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
        .setup(|e, c| {
            let mode = c.word(0);
            e.register_double(MATRIX_EQ, move |_, _| u32::from(mode != 0).into_ret());
            e.register_double(POINT_DIFFERS, move |_, _| u32::from(mode == 1).into_ret());
            let a = e.mem.alloc(0x34);
            let b = e.mem.alloc(0x34);
            let (sa, sb) = match mode {
                2 => (0x3f80_0000, 0x3f80_0000),
                3 => (0x0000_0000, 0x8000_0000),
                4 => (0x3f80_0000, 0x4000_0000),
                5 => (0x7fc0_0001, 0x7fc0_0001),
                _ => (0x3f80_0000, 0x7f80_0001),
            };
            e.mem.set_u32(a + 0x30, sa);
            e.mem.set_u32(b + 0x30, sb);
            vec![a, b]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a8_6c80, transform::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            register_stream_doubles(e);
            e.register(FAKE_READ, |e, a| {
                for i in 0..a[2] / 4 {
                    e.mem.set_u32(a[1] + i * 4, 0x3f80_0000 + i);
                }
                a[2].into_ret()
            });
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            let this = e.mem.alloc(0x34);
            vec![this, stream]
        })
        .run()
        .assert_same();
}
