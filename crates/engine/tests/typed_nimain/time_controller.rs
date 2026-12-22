//! Differential tests for `NiTimeController` (`00a6cc80`..`00a6d830`, excluding `00a6cd60`).

use super::math_world::{
    all_viewer_doubles, make_rtti, make_stream, make_viewer_strings, object_world,
    ROUNDING_BY_THREAD,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::time_controller::{self, NiTimeController};
use engine_typed::nimain::NIMAIN;

const NO_TIME_FLOAT: u32 = 0x0101_5f5c;
const MAX_FLOAT: u32 = 0x0109_c820;
const NI_AV_OBJECT_RTTI: u32 = 0x011f_4280;
const CLONE_MAP_GET_AT: u32 = 0x00a5_3c30;
const NOTHING_STUB: u32 = 0x00a8_9af0;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const NI_SPRINTF: u32 = 0x00a3_05b0;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const CONTROLLER_HEAD_ASSIGN: u32 = 0x00a5_f860;
const FAKE_SLOT_BASE: u32 = 0x00ff_3400;
const FAKE_READ: u32 = 0x00ff_34e0;
const FAKE_WRITE: u32 = 0x00ff_34e4;
const FAKE_SAVE_LINK: u32 = 0x00ff_34e8;

fn tc_world(e: &mut Engine) {
    object_world(e);
    e.map(0x0101_5000, 0x1000);
    e.map(0x0109_c000, 0x1000);
    e.mem.set_u32(NO_TIME_FLOAT, 0xff7f_ffff);
    e.mem.set_u32(MAX_FLOAT, 0x7f7f_ffff);
}

fn make_vtable(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(0xc0);
    for slot in [0x04u32, 0x08, 0x0c, 0x48, 0x54, 0x68, 0x8c, 0xa0, 0xac] {
        let addr = FAKE_SLOT_BASE + slot;
        e.mem.set_u32(vt + slot, addr);
        e.register(addr, |_, _| Ret::default());
    }
    vt
}

#[test]
fn time_controller_equality_start_stop_and_lifecycle() {
    Diff::new(entry!(0x00a6_d280, time_controller::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a6_cc80,
        time_controller::is_equal(Ptr<NiTimeController>, Ptr<NiTimeController>) -> bool
    ))
    .family(&NIMAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        tc_world(e);
        let rtti_a = make_rtti(e, b"NiTimeController", 0);
        let rtti_b = make_rtti(e, b"Other", 0);
        let vt_a = make_vtable(e);
        let vt_b = e.mem.alloc(0x10);
        e.register_double(FAKE_SLOT_BASE + 0x08, move |_, _| rtti_a.into_ret());
        e.register_double(FAKE_SLOT_BASE + 0x10, move |_, _| rtti_b.into_ret());
        e.mem.set_u32(vt_b + 8, FAKE_SLOT_BASE + 0x10);
        let a = e.mem.alloc(0x34);
        let b = e.mem.alloc(0x34);
        e.mem.set_u32(a, vt_a);
        e.mem.set_u32(b, if c.word(0) == 0 { vt_b } else { vt_a });
        e.mem.set_u16(a + 8, 0x4c);
        e.mem
            .set_u16(b + 8, if c.word(0) == 1 { 0x4d } else { 0x4c });
        e.mem.set_u32(a + 0x0c, 0x3f80_0000);
        e.mem.set_u32(b + 0x0c, 0x3f80_0000);
        match c.word(0) {
            2 => {
                e.mem.set_u32(a + 0x10, 0x0000_0000);
                e.mem.set_u32(b + 0x10, 0x8000_0000);
            }
            3 => e.mem.set_u32(b + 0x14, 0x7fc0_0001),
            4 => e.mem.set_u32(a + 0x2c, 0x5000),
            5 => e.mem.set_u32(b + 0x2c, 0x5000),
            _ => {
                e.mem.set_u32(a + 0x2c, 0x5000);
                e.mem.set_u32(b + 0x2c, 0x6000);
            }
        }
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_cd00,
        time_controller::chain_length(Ptr<NiTimeController>) -> u32
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 3])])
    .setup(|e, c| {
        let mut head = 0u32;
        for _ in 0..c.word(0) {
            let n = e.mem.alloc(0x34);
            e.mem.set_u32(n + 0x30, head);
            head = n;
        }
        vec![head]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_cd10,
        time_controller::start(Ptr<NiTimeController>, f32)
    ))
    .family(&NIMAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Flag, Input::Of(&[0x4020_0000, 0x7f80_0001])])
    .setup(|e, c| {
        tc_world(e);
        let this = e.mem.alloc(0x34);
        e.mem.set_u16(this + 8, c.word(0) as u16);
        vec![this, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_cd30,
        time_controller::stop(Ptr<NiTimeController>)
    ))
    .family(&NIMAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0x08, 0x09])])
    .setup(|e, c| {
        tc_world(e);
        let this = e.mem.alloc(0x34);
        e.mem.set_u16(this + 8, c.word(0) as u16);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_d220,
        time_controller::construct(Ptr<NiTimeController>) -> Ptr<NiTimeController>
    ))
    .family(&NIMAIN)
    .control_words(ROUNDING_BY_THREAD)
    .setup(|e, _| {
        tc_world(e);
        vec![e.mem.alloc(0x34)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_d290,
        time_controller::destruct(Ptr<NiTimeController>)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        tc_world(e);
        let vt = make_vtable(e);
        let this = e.mem.alloc(0x34);
        if c.word(0) != 0 {
            let next = e.mem.alloc(0x34);
            e.mem.set_u32(next, vt);
            e.mem.set_u32(next + 4, 1);
            e.mem.set_u32(this + 0x30, next);
        }
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_d590,
        time_controller::scalar_deleting_destructor(
            Ptr<NiTimeController>,
            u32,
        ) -> Ptr<NiTimeController>
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        tc_world(e);
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        let vt = make_vtable(e);
        let this = e.mem.alloc(0x34);
        let next = e.mem.alloc(0x34);
        e.mem.set_u32(next, vt);
        e.mem.set_u32(next + 4, 1);
        e.mem.set_u32(this + 0x30, next);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn time_controller_cloning_targets_and_animations() {
    Diff::new(entry!(
        0x00a6_cfe0,
        time_controller::copy_members(Ptr<NiTimeController>, Ptr<NiTimeController>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        tc_world(e);
        let vt_a = make_vtable(e);
        let vt_b = e.mem.alloc(0x10);
        e.register(FAKE_SLOT_BASE + 0x08, |_, _| 0x1111u32.into_ret());
        e.register(FAKE_SLOT_BASE + 0x10, |_, _| 0x2222u32.into_ret());
        e.mem.set_u32(vt_b + 8, FAKE_SLOT_BASE + 0x10);
        let mode = c.word(0);
        let target = e.mem.alloc(0x20);
        let cloned_target = e.mem.alloc(0x20);
        e.mem.set_u32(target, vt_a);
        e.mem
            .set_u32(cloned_target, if mode == 3 { vt_b } else { vt_a });
        let cloned_next = e.mem.alloc(0x34);
        e.mem.set_u32(cloned_next, vt_a);
        e.mem.set_u32(cloned_next + 4, 1);
        e.register_double(FAKE_SLOT_BASE + 0x48, move |_, _| cloned_next.into_ret());
        e.register_double(CLONE_MAP_GET_AT, move |e, a| {
            if mode >= 2 {
                e.mem.set_u32(a[2], cloned_target);
                1u32.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        let this = e.mem.alloc(0x34);
        let clone = e.mem.alloc(0x34);
        e.mem.set_u32(this + 0x0c, 0x7f80_0001);
        if mode != 0 {
            e.mem.set_u32(this + 0x2c, target);
            let next = e.mem.alloc(0x34);
            e.mem.set_u32(next, vt_a);
            e.mem.set_u32(this + 0x30, next);
        }
        let cloning = super::math_world::cloning_process(e);
        vec![this, clone, cloning]
    })
    .goes_by_address(&[0x00b5_7ea0, 0x00a5_3c30])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_d0c0,
        time_controller::process_clone(Ptr<NiTimeController>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        tc_world(e);
        let vt = make_vtable(e);
        let this = e.mem.alloc(0x34);
        if c.word(0) != 0 {
            let next = e.mem.alloc(0x34);
            e.mem.set_u32(next, vt);
            e.mem.set_u32(this + 0x30, next);
        }
        vec![this, super::math_world::cloning_process(e)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_d0f0,
        time_controller::register_streamables(Ptr<NiTimeController>, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        tc_world(e);
        let vt = make_vtable(e);
        let mode = c.word(0);
        let stream_vt = e.mem.alloc(0x30);
        e.mem.set_u32(stream_vt + 0x24, FAKE_SLOT_BASE + 0x14);
        e.register_double(FAKE_SLOT_BASE + 0x14, move |_, _| {
            u32::from(mode != 0).into_ret()
        });
        let stream = e.mem.alloc(0x20);
        e.mem.set_u32(stream, stream_vt);
        let this = e.mem.alloc(0x34);
        if mode == 2 {
            let next = e.mem.alloc(0x34);
            e.mem.set_u32(next, vt);
            e.mem.set_u32(this + 0x30, next);
        }
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a6_d2d0, time_controller::start_animations(Ptr)))
        .family(&NIMAIN)
        .control_words(ROUNDING_BY_THREAD)
        .setup(|e, _| {
            tc_world(e);
            let vt_node = make_vtable(e);
            let vt_leaf = e.mem.alloc(0xc0);
            let derived_rtti = e.mem.alloc(8);
            e.mem.set_u32(derived_rtti + 4, NI_AV_OBJECT_RTTI);
            e.register_double(FAKE_SLOT_BASE + 0x08, move |_, _| derived_rtti.into_ret());
            e.register(FAKE_SLOT_BASE + 0x0c, |_, _| 1u32.into_ret());
            e.register(FAKE_SLOT_BASE + 0x18, |_, _| 0u32.into_ret());
            e.mem.set_u32(vt_leaf + 8, FAKE_SLOT_BASE + 0x18);
            e.mem.set_u32(vt_leaf + 0x0c, FAKE_SLOT_BASE + 0x18);
            let ctrl = e.mem.alloc(0x34);
            e.mem.set_u32(ctrl, vt_node);
            let prop_ctrl = e.mem.alloc(0x34);
            e.mem.set_u32(prop_ctrl, vt_node);
            let prop = e.mem.alloc(0x20);
            e.mem.set_u32(prop, vt_leaf);
            e.mem.set_u32(prop + 0x0c, prop_ctrl);
            let item = e.mem.alloc(0x0c);
            e.mem.set_u32(item + 8, prop);
            let child = e.mem.alloc(0x20);
            e.mem.set_u32(child, vt_leaf);
            let kids = e.mem.alloc(8);
            e.mem.set_u32(kids, child);
            let root = e.mem.alloc(0xb0);
            e.mem.set_u32(root, vt_node);
            e.mem.set_u32(root + 0x0c, ctrl);
            e.mem.set_u32(root + 0x24, item);
            e.mem.set_u32(root + 0xa0, kids);
            e.mem.set_u16(root + 0xa6, 2);
            vec![root]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a6_d390,
        time_controller::start_animations_at_time(Ptr, f32)
    ))
    .family(&NIMAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0x3f80_0000, 0x7f80_0001])])
    .setup(|e, c| {
        tc_world(e);
        let vt_node = make_vtable(e);
        let vt_leaf = e.mem.alloc(0xc0);
        e.register(FAKE_SLOT_BASE + 0x08, |_, _| NI_AV_OBJECT_RTTI.into_ret());
        e.register(FAKE_SLOT_BASE + 0x0c, |_, _| 1u32.into_ret());
        e.register(FAKE_SLOT_BASE + 0x18, |_, _| 0u32.into_ret());
        e.mem.set_u32(vt_leaf + 8, FAKE_SLOT_BASE + 0x18);
        e.mem.set_u32(vt_leaf + 0x0c, FAKE_SLOT_BASE + 0x18);
        let ctrl = e.mem.alloc(0x34);
        e.mem.set_u32(ctrl, vt_node);
        let prop_ctrl = e.mem.alloc(0x34);
        e.mem.set_u32(prop_ctrl, vt_node);
        let prop = e.mem.alloc(0x20);
        e.mem.set_u32(prop, vt_leaf);
        e.mem.set_u32(prop + 0x0c, prop_ctrl);
        let item = e.mem.alloc(0x0c);
        e.mem.set_u32(item + 8, prop);
        let child = e.mem.alloc(0x20);
        e.mem.set_u32(child, vt_leaf);
        let kids = e.mem.alloc(4);
        e.mem.set_u32(kids, child);
        let root = e.mem.alloc(0xb0);
        e.mem.set_u32(root, vt_node);
        e.mem.set_u32(root + 0x0c, ctrl);
        e.mem.set_u32(root + 0x24, item);
        e.mem.set_u32(root + 0xa0, kids);
        e.mem.set_u16(root + 0xa6, 1);
        vec![root, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_d450,
        time_controller::set_target(Ptr<NiTimeController>, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[CONTROLLER_HEAD_ASSIGN])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        tc_world(e);
        e.register(CONTROLLER_HEAD_ASSIGN, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            a[0].into_ret()
        });
        let vt = make_vtable(e);
        let mode = c.word(0);
        e.register_double(FAKE_SLOT_BASE + 0xa0, move |_, _| {
            u32::from(mode == 4).into_ret()
        });
        let this = e.mem.alloc(0x34);
        e.mem.set_u32(this, vt);
        e.mem.set_u32(this + 4, 2);
        let old = e.mem.alloc(0x20);
        e.mem.set_u32(old + 0x0c, this);
        let target = e.mem.alloc(0xc4);
        let geom_data = e.mem.alloc(0x44);
        e.mem.set_u16(geom_data + 0x38, 0x4000);
        e.mem.set_u32(target + 0xb8, geom_data);
        match mode {
            0 => {
                e.mem.set_u32(this + 0x2c, target);
                vec![this, target]
            }
            1 => {
                e.mem.set_u32(this + 0x2c, old);
                vec![this, 0]
            }
            2 => {
                e.mem.set_u32(target + 0x0c, this);
                vec![this, target]
            }
            _ => {
                e.mem.set_u32(this + 0x2c, old);
                vec![this, target]
            }
        }
    })
    .run()
    .assert_same();
}

#[test]
fn time_controller_streaming_and_viewer_strings() {
    Diff::new(entry!(
        0x00a6_d500,
        time_controller::link_object(Ptr<NiTimeController>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        tc_world(e);
        let vt = make_vtable(e);
        let mode = c.word(0);
        e.register_double(FAKE_SLOT_BASE + 0xa0, move |_, _| {
            u32::from(mode != 0).into_ret()
        });
        let next = e.mem.alloc(0x34);
        e.mem.set_u32(next, vt);
        e.mem.set_u32(next + 4, 1);
        let target = e.mem.alloc(0xc4);
        let geom_data = e.mem.alloc(0x44);
        e.mem.set_u16(geom_data + 0x38, 0x4000);
        e.mem.set_u32(target + 0xb8, geom_data);
        let version = if mode == 0 { 0x0a00_0110 } else { 0x0a00_010f };
        let stream = make_stream(e, version, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        let this = e.mem.alloc(0x34);
        super::math_world::stream_links(
            e,
            stream,
            &[],
            0,
            &[next, if mode == 1 { 0 } else { target }],
            0,
        );
        e.mem.set_u32(this, vt);
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_d5e0,
        time_controller::load_binary(Ptr<NiTimeController>, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[
        0x0a00_0100,
        0x0a00_0102,
        0x0a01_0000,
        0x1402_0007,
    ])])
    .setup(|e, c| {
        tc_world(e);
        let this = super::math_world::stream_object(e, 0x34, b"NiTimeController");
        e.register_double(FAKE_READ, move |e, a| {
            if a[2] == 2 {
                e.mem.set_u16(a[1], 0x00bf);
            } else {
                // Group and link IDs are read into temporaries, floats into the controller.
                let value = if (this..this + 0x34).contains(&a[1]) {
                    0x3f80_0000
                } else {
                    0
                };
                e.mem.set_u32(a[1], value);
            }
            a[2].into_ret()
        });
        let stream = make_stream(e, c.word(0), FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_d730,
        time_controller::save_binary(Ptr<NiTimeController>, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NOTHING_STUB])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        tc_world(e);
        e.register(NOTHING_STUB, |_, _| Ret::default());
        e.register(FAKE_WRITE, |_, a| a[2].into_ret());
        e.register(FAKE_SAVE_LINK, |_, _| Ret::default());
        let vt_skip = make_vtable(e);
        let vt_keep = e.mem.alloc(0xc0);
        e.mem.set_u32(vt_keep + 0xac, FAKE_SLOT_BASE + 0x1c);
        e.register(FAKE_SLOT_BASE + 0xac, |_, _| 0u32.into_ret());
        e.register(FAKE_SLOT_BASE + 0x1c, |_, _| 1u32.into_ret());
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        let this = e.mem.alloc(0x34);
        let n1 = e.mem.alloc(0x34);
        e.mem.set_u32(n1, vt_skip);
        if c.word(0) != 0 {
            let n2 = e.mem.alloc(0x34);
            e.mem.set_u32(n2, vt_keep);
            e.mem.set_u32(n1 + 0x30, n2);
        }
        e.mem.set_u32(this + 0x30, n1);
        e.mem.set_u32(this + 0x2c, 0x4567);
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_d120,
        time_controller::get_anim_type_viewer_string(u32, u32) -> u32
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        e.register(NI_SPRINTF, |_, _| 0u32.into_ret());
        let name = e.mem.alloc(8);
        e.mem.write(name, b"anim\0");
        vec![name, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_d190,
        time_controller::get_cycle_type_viewer_string(u32, u32) -> u32
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        e.register(NI_SPRINTF, |_, _| 0u32.into_ret());
        let name = e.mem.alloc(8);
        e.mem.write(name, b"cycle\0");
        vec![name, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_d830,
        time_controller::get_viewer_strings(Ptr<NiTimeController>, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[ARRAY_SET_AT, NI_ALLOC])
    .control_words(ROUNDING_BY_THREAD)
    .setup(|e, _| {
        tc_world(e);
        all_viewer_doubles(e);
        e.mem.write(0x0109_c94c, b"anim\0");
        e.mem.write(0x0109_c940, b"cycle\0");
        let this = e.mem.alloc(0x34);
        e.mem.set_u16(this + 8, 0x001b);
        e.mem.set_u32(this + 0x0c, 0x7f80_0001);
        e.mem.set_u32(this + 0x2c, 0x9999);
        let strings = make_viewer_strings(e, 1, 4);
        vec![this, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
