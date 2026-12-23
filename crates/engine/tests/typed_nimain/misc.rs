//! Differential tests for standalone `NiMain` helpers (`00a59c90`, `00a62ae0`, `00a62af0`,
//! `00a632b0`, `00a68c80`, `00a68ce0`, `00a69690`).

use super::math_world::{make_stream, object_world, ROUNDING_BY_THREAD};
use crate::configure::Configure;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{misc, NIMAIN};

const RENDERER_INSTANCE: u32 = 0x011f_4748;
const FIRST_SHUTDOWN_SLOT: u32 = 0x011f_4784;
const SECOND_SHUTDOWN_SLOT: u32 = 0x011f_4788;
const FAKE_SLOT_A8: u32 = 0x00ff_33d0;
const FAKE_SLOT_FC: u32 = 0x00ff_33d4;
const FAKE_DESTROY: u32 = 0x00ff_33d8;
const FAKE_READ: u32 = 0x00ff_33dc;
const FAKE_WRITE: u32 = 0x00ff_33e0;
const FAKE_SAVE_LINK: u32 = 0x00ff_33e4;

fn misc_diff(diff: Diff) -> Diff {
    diff.family(&NIMAIN).control_words(&[MAIN_THREAD])
}

#[test]
fn misc_update_renderer_shutdown_point2_and_clamp() {
    Diff::new(entry!(
        0x00a5_9c90,
        misc::update_slot_a8_and_child(Ptr, u32)
    ))
    .with(misc_diff)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        e.register(FAKE_SLOT_A8, |_, _| Ret::default());
        e.register(FAKE_SLOT_FC, |_, _| Ret::default());
        let vt = e.mem.alloc(0x100);
        e.mem.set_u32(vt + 0xa8, FAKE_SLOT_A8);
        e.mem.set_u32(vt + 0xfc, FAKE_SLOT_FC);
        let this = e.mem.alloc(0x20);
        e.mem.set_u32(this, vt);
        if c.word(0) != 0 {
            let child = e.mem.alloc(0x10);
            e.mem.set_u32(child, vt);
            e.mem.set_u32(this + 0x18, child);
        }
        vec![this, 0x66]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a6_2ae0, misc::clear_renderer_instance()))
        .with(misc_diff)
        .setup(|e, _| {
            object_world(e);
            e.mem.set_u32(RENDERER_INSTANCE, 0x1234_5678);
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a6_2af0, misc::construct_renderer(Ptr) -> Ptr))
        .with(misc_diff)
        .setup(|e, _| {
            object_world(e);
            let this = e.mem.alloc(0x280);
            for off in (0..0x280u32).step_by(4) {
                e.mem.set_u32(this + off, 0x3333_3333);
            }
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a6_32b0, misc::destroy_shutdown_objects()))
        .with(misc_diff)
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            object_world(e);
            e.register(FAKE_DESTROY, |_, _| Ret::default());
            let vt = e.mem.alloc(8);
            e.mem.set_u32(vt, FAKE_DESTROY);
            let obj1 = e.mem.alloc(8);
            let obj2 = e.mem.alloc(8);
            e.mem.set_u32(obj1, vt);
            e.mem.set_u32(obj2, vt);
            e.mem.set_u32(
                FIRST_SHUTDOWN_SLOT,
                if c.word(0) & 1 != 0 { obj1 } else { 0 },
            );
            e.mem.set_u32(
                SECOND_SHUTDOWN_SLOT,
                if c.word(0) & 2 != 0 { obj2 } else { 0 },
            );
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a6_8c80, misc::load_point2_binary(Ptr, u32)))
        .with(misc_diff)
        .setup(|e, _| {
            let seq = std::rc::Rc::new(std::cell::Cell::new(0u32));
            let s = seq.clone();
            e.register_double(FAKE_READ, move |e, a| {
                let n = s.get() + 1;
                s.set(n);
                e.mem.set_u32(a[1], 0x100 * n);
                4u32.into_ret()
            });
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![e.mem.alloc(8), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a6_8ce0, misc::save_point2_binary(Ptr, u32)))
        .with(misc_diff)
        .setup(|e, _| {
            e.register(FAKE_WRITE, |_, _| 3u32.into_ret());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            let pt = e.mem.alloc(8);
            e.mem.set_u32(pt, 0x3f80_0000);
            e.mem.set_u32(pt + 4, 0x4000_0000);
            vec![pt, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a6_9690, misc::clamp_color_to_one(Ptr)))
        .family(&NIMAIN)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let this = e.mem.alloc(0x10);
            e.mem.set_f32(this, 1.5);
            e.mem
                .set_f32(this + 4, if c.word(0) == 0 { 0.25 } else { 1.0 });
            e.mem.set_u32(
                this + 8,
                if c.word(0) == 0 {
                    0x7fc0_0000
                } else {
                    0x4040_0000
                },
            );
            e.mem.set_f32(this + 12, 7.0);
            vec![this]
        })
        .run()
        .assert_same();
}
