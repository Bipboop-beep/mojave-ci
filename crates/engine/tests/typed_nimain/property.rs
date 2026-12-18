//! `NiProperty`'s natives against their translations: the binary load (only old files read the
//! flags) and the viewer strings.

use super::math_world::{object_viewer_doubles, object_world};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{property, NIMAIN};

const STREAM_LOAD_FIXED: u32 = 0x00a6_4df0;
const STREAM_LOAD_CSTR: u32 = 0x00a6_4ea0;
const STREAM_READ_MULTI: u32 = 0x00a6_4670;
const STREAM_READ_LINK: u32 = 0x00a6_45b0;
const RTTI: u32 = 0x011f_4420;
const FAKE_READ: u32 = 0x00ff_2700;

#[test]
fn property_load_binary() {
    Diff::new(entry!(0x00a5_d7f0, property::load_binary(Ptr, Ptr)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0x0a00_0101, 0x0a00_0102, 0x0a00_0103, 0])])
        .setup(|e, c| {
            object_world(e);
            e.register(STREAM_LOAD_FIXED, |_, _| Ret::default());
            e.register(STREAM_LOAD_CSTR, |_, _| Ret::default());
            e.register(STREAM_READ_MULTI, |_, _| Ret::default());
            e.register(STREAM_READ_LINK, |_, _| Ret::default());
            e.register(0x00a6_34e0, |_, _| 0u32.into_ret());
            e.register(FAKE_READ, |e, a| {
                if a[2] == 4 {
                    e.mem.set_u32(a[1], 0);
                } else {
                    e.mem.set_u16(a[1], 0xbeef);
                }
                a[2].into_ret()
            });
            let vt = e.mem.alloc(0x90);
            e.mem.set_u32(vt + 0x84, 0x00ff_2704);
            e.register(0x00ff_2704, |_, _| Ret::default());
            let this = e.mem.alloc(0x18);
            e.mem.set_u32(this, vt);
            let stream = e.mem.alloc(0x5c4);
            let input = e.mem.alloc(0x10);
            e.mem.set_u32(input + 4, 10);
            e.mem.set_u32(input + 8, FAKE_READ);
            e.mem.set_u32(stream + 0xd8, c.word(0));
            e.mem.set_u32(stream + 0x24c, input);
            vec![this, stream]
        })
        .run()
        .assert_same();
}

#[test]
fn property_get_viewer_strings() {
    Diff::new(entry!(0x00a5_d850, property::get_viewer_strings(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[0x0096_ae90, 0x00aa_1070])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            object_world(e);
            e.mem.set_u32(RTTI, 0x5151_0001);
            object_viewer_doubles(e);
            let this = e.mem.alloc(0x40);
            let strings = e.mem.alloc(0x10);
            let (capacity, size) = match c.word(0) {
                0 => (4u16, 2u16),
                1 => (3, 3),
                2 => (0, 0),
                _ => (1, 0),
            };
            e.mem.set_u16(strings + 8, capacity);
            e.mem.set_u16(strings + 0xa, size);
            e.mem.set_u16(strings + 0xe, 5);
            vec![this, strings]
        })
        .run()
        .assert_same();
}
