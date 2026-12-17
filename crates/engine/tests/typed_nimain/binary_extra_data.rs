//! Differential tests for `NiBinaryExtraData` (`00a7f870`..`00a7fa90`, `00a89ae0`).

use super::math_world::{all_viewer_doubles, make_stream, make_viewer_strings, object_world};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{binary_extra_data, NIMAIN};

const EXTRA_REGISTER_STREAMABLES: u32 = 0x00a7_b290;
const EXTRA_SAVE_BINARY: u32 = 0x00a7_b2c0;
const EXTRA_CONSTRUCT: u32 = 0x00a7_b2e0;
const EXTRA_COPY_MEMBERS: u32 = 0x00a7_b330;
const EXTRA_LOAD_BINARY: u32 = 0x00a7_b4a0;
const EXTRA_GET_VIEWER_STRINGS: u32 = 0x00a7_b580;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_NEW: u32 = 0x00aa_13e0;
const FAKE_READ: u32 = 0x00ff_2200;
const FAKE_WRITE: u32 = 0x00ff_2204;
const FAKE_SAVE_LINK: u32 = 0x00ff_2208;

fn fill_bytes(e: &mut Engine, data: &[u8]) -> u32 {
    let buf = e.mem.alloc(data.len().max(1) as u32);
    for (i, &b) in data.iter().enumerate() {
        e.mem.set_u8(buf + i as u32, b);
    }
    buf
}

#[test]
fn binary_extra_data_streamables_is_equal_and_create_object() {
    Diff::new(entry!(
        0x00a8_9ae0,
        binary_extra_data::register_streamables(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let ok = c.word(0);
        e.register_double(EXTRA_REGISTER_STREAMABLES, move |_, _| ok.into_ret());
        vec![e.mem.alloc(0x14), e.mem.alloc(0x40)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_f870,
        binary_extra_data::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        let this = e.mem.alloc(0x14);
        let a = fill_bytes(e, &[1, 2, 3, 4, 5, 6, 7]);
        e.mem.set_u32(this + 0x0c, a);
        e.mem.set_u32(this + 0x10, 7);
        if c.word(0) == 0 {
            return vec![this, 0];
        }
        let other = e.mem.alloc(0x14);
        let (b_bytes, b_len): (&[u8], u32) = match c.word(0) {
            1 => (&[1, 2, 3, 4, 5], 5),
            2 => (&[1, 9, 3, 4, 5, 6, 7], 7),
            3 => (&[1, 2, 3, 4, 5, 6, 9], 7),
            4 => {
                e.mem.set_u32(this + 0x10, 0);
                (&[], 0)
            }
            _ => (&[1, 2, 3, 4, 5, 6, 7], 7),
        };
        let b = fill_bytes(e, b_bytes);
        e.mem.set_u32(other + 0x0c, b);
        e.mem.set_u32(other + 0x10, b_len);
        vec![this, other]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a7_f8e0, binary_extra_data::create_object() -> Ptr))
        .family(&NIMAIN)
        .goes_by_address(&[NI_NEW])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            let ok = c.word(0) != 0;
            e.register_double(NI_NEW, move |e, a| {
                if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
            });
            e.register(EXTRA_CONSTRUCT, |e, a| {
                e.mem.set_u32(a[0] + 0x0c, 0xdead);
                e.mem.set_u32(a[0] + 0x10, 0xbeef);
                a[0].into_ret()
            });
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn binary_extra_data_clone_stream_and_viewer_strings() {
    Diff::new(entry!(
        0x00a7_f920,
        binary_extra_data::create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, NI_ALLOC, 0x00ec_44d0])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .expect_stops(|c| c.word(0) == 2)
    .setup(|e, c| {
        let mode = c.word(0);
        e.register_double(NI_NEW, move |e, a| {
            if mode == 2 { 0 } else { e.mem.alloc(a[0]) }.into_ret()
        });
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        e.register(EXTRA_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(EXTRA_COPY_MEMBERS, |_, _| Ret::default());
        let this = e.mem.alloc(0x14);
        if mode == 1 {
            let src = fill_bytes(e, &[10, 20, 30, 40, 50]);
            e.mem.set_u32(this + 0x0c, src);
            e.mem.set_u32(this + 0x10, 5);
        }
        vec![this, e.mem.alloc(0x10)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_f9a0,
        binary_extra_data::load_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 6])])
    .setup(|e, c| {
        let size = c.word(0);
        e.register(EXTRA_LOAD_BINARY, |_, _| Ret::default());
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        let call_n = std::rc::Rc::new(std::cell::Cell::new(0u32));
        let cn = call_n.clone();
        e.register_double(FAKE_READ, move |e, a| {
            let n = cn.get();
            cn.set(n + 1);
            if n == 0 {
                e.mem.set_u32(a[1], size);
            } else {
                for i in 0..a[2] {
                    e.mem.set_u8(a[1] + i, (i as u8).wrapping_add(0x21));
                }
            }
            a[2].into_ret()
        });
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![e.mem.alloc(0x14), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_fa20,
        binary_extra_data::save_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 5])])
    .setup(|e, c| {
        e.register(EXTRA_SAVE_BINARY, |_, _| Ret::default());
        e.register(FAKE_WRITE, |_, a| a[2].into_ret());
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        let this = e.mem.alloc(0x14);
        let len = c.word(0);
        if len != 0 {
            let buf = fill_bytes(e, &[7, 8, 9, 10, 11]);
            e.mem.set_u32(this + 0x0c, buf);
            e.mem.set_u32(this + 0x10, len);
        }
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_fa90,
        binary_extra_data::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[0x0096_ae90])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        object_world(e);
        all_viewer_doubles(e);
        e.mem.set_u32(0x011f_4ab8, 0x5151_00b8);
        e.register(EXTRA_GET_VIEWER_STRINGS, |_, _| Ret::default());
        let this = e.mem.alloc(0x14);
        e.mem.set_u32(this + 0x10, 42);
        let strings = make_viewer_strings(e, 4, 2);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
