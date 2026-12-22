//! Differential tests for `NiSwitchNode` (`00a93ca0`..`00a94680`).

use super::math_world::{
    all_viewer_doubles, make_rtti, make_stream, make_viewer_strings, object_world,
    register_stream_doubles,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_core::types::NiTArray;
use engine_typed::nimain::switch_node::{self, NiSwitchNode};
use engine_typed::nimain::NIMAIN;

const UPDATE_OBJECT_CONTROLLERS: u32 = 0x004e_ff50;
const ARRAY_SET_SIZE: u32 = 0x0096_ad30;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const AV_CULL: u32 = 0x00a5_9e00;
const NODE_UPDATE_DOWNWARD: u32 = 0x00a5_dd70;
const NODE_UPDATE_SELECTED: u32 = 0x00a5_ded0;
const NODE_UPDATE_RIGID: u32 = 0x00a5_e1f0;
const NODE_UPDATE_CONTROLLERS: u32 = 0x00a5_e280;
const NODE_UPDATE_WORLD_BOUND: u32 = 0x00a5_e2d0;
const NODE_DETACH_CHILD_AT: u32 = 0x00a5_e690;
const NODE_DETACH_CHILD: u32 = 0x00a5_e780;
const NODE_DESTRUCT: u32 = 0x00a5_e930;
const NODE_CONSTRUCT: u32 = 0x00a5_ecb0;
const NODE_ATTACH_CHILD: u32 = 0x00a5_ed10;
const NODE_SET_AT: u32 = 0x00a5_ee30;
const NOTHING_STUB: u32 = 0x00a8_9af0;
const REV_REMOVE_AT: u32 = 0x00a9_3c50;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const MATRIX_EQ: u32 = 0x004d_9ae0;
const POINT_DIFFERS: u32 = 0x0043_9090;
const NULL_BOUND: u32 = 0x011f_4288;
const FAKE_SLOT_BASE: u32 = 0x00ff_3200;
const FAKE_READ: u32 = 0x00ff_32e0;
const FAKE_WRITE: u32 = 0x00ff_32e4;
const FAKE_SAVE_LINK: u32 = 0x00ff_32e8;

fn make_vtable(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(0xc0);
    for slot in [0x04u32, 0x08, 0x8c, 0xa4, 0xa8, 0xac, 0xb8] {
        let addr = FAKE_SLOT_BASE + slot;
        e.mem.set_u32(vt + slot, addr);
        e.register(addr, |_, _| Ret::default());
    }
    vt
}

fn make_switch(
    e: &mut Engine,
    vt: u32,
    children: &[u32],
    revs: &[u32],
    flags: u16,
    index: i32,
) -> u32 {
    let this = e.mem.alloc(0xcc);
    e.mem.set_u32(this, vt);
    let bound = e.mem.alloc(0x10);
    e.mem.set_u32(this + 0x20, bound);
    let cbase = e.mem.alloc((children.len().max(2) * 4) as u32);
    for (i, &c) in children.iter().enumerate() {
        e.mem.set_u32(cbase + i as u32 * 4, c);
    }
    e.mem.set_u32(this + 0xa0, cbase);
    e.mem.set_u16(this + 0xa4, children.len().max(2) as u16);
    e.mem.set_u16(this + 0xa6, children.len() as u16);
    e.mem.set_u16(this + 0xac, flags);
    e.mem.set_u32(this + 0xb0, index as u32);
    e.mem.set_f32(this + 0xb4, 2.5);
    e.mem.set_u32(this + 0xb8, 4);
    let rbase = e.mem.alloc((revs.len().max(2) * 4) as u32);
    for (i, &r) in revs.iter().enumerate() {
        e.mem.set_u32(rbase + i as u32 * 4, r);
    }
    e.mem.set_u32(this + 0xc0, rbase);
    e.mem.set_u16(this + 0xc4, revs.len().max(1) as u16);
    e.mem.set_u16(this + 0xc6, revs.len() as u16);
    e.mem
        .set_u16(this + 0xc8, revs.iter().filter(|&&r| r != 0).count() as u16);
    e.mem.set_u16(this + 0xca, 2);
    this
}

fn make_child(e: &mut Engine, vt: u32, with_bound: bool, av_flags: u32) -> u32 {
    let child = e.mem.alloc(0x40);
    e.mem.set_u32(child, vt);
    e.mem.set_u32(child + 4, 2);
    if with_bound {
        let b = e.mem.alloc(0x10);
        e.mem.set_f32(b, 1.0);
        e.mem.set_f32(b + 4, 2.0);
        e.mem.set_f32(b + 8, 3.0);
        e.mem.set_f32(b + 12, 4.5);
        e.mem.set_u32(child + 0x20, b);
    }
    e.mem.set_u32(child + 0x30, av_flags);
    child
}

fn setup_null_bound(e: &mut Engine) {
    object_world(e);
    e.mem.set_f32(NULL_BOUND, 0.0);
    e.mem.set_f32(NULL_BOUND + 12, 9.0);
}

#[test]
fn switch_node_detach_attach_set_at_and_lifecycle() {
    Diff::new(entry!(0x00a9_43f0, switch_node::get_rtti() -> u32))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a9_3ca0,
        switch_node::detach_child(Ptr<NiSwitchNode>, u32, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NODE_DETACH_CHILD])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        object_world(e);
        let vt = make_vtable(e);
        let c0 = make_child(e, vt, false, 0);
        let c1 = make_child(e, vt, false, 0);
        let held = make_child(e, vt, false, 0);
        let mode = c.word(0);
        let target = match mode {
            0 => c0,
            1 => c1,
            2 => 0x9999,
            _ => c1,
        };
        let this = make_switch(e, vt, &[c0, c1], &[5, 7], 1, 1);
        let out = e.mem.alloc(4);
        if mode == 0 {
            e.mem.set_u32(out, held);
        } else if mode == 3 {
            e.mem.set_u32(out, c1);
        }
        e.register_double(NODE_DETACH_CHILD, move |e, a| {
            if mode == 1 {
                let base = e.mem.u32(a[0] + 0xa0);
                e.mem.set_u32(base + 4, 0);
            }
            e.mem.set_u32(a[2], if mode == 2 { 0 } else { target });
            Ret::default()
        });
        vec![this, target, out]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_3dd0,
        switch_node::detach_child_at(Ptr<NiSwitchNode>, u32, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NODE_DETACH_CHILD_AT, REV_REMOVE_AT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 5])])
    .setup(|e, c| {
        object_world(e);
        let vt = make_vtable(e);
        let c0 = make_child(e, vt, false, 0);
        let this = make_switch(e, vt, &[c0], &[3], 1, 0);
        let out = e.mem.alloc(4);
        e.register(REV_REMOVE_AT, |_, _| Ret::default());
        e.register_double(NODE_DETACH_CHILD_AT, move |e, a| {
            e.mem.set_u32(a[2], if a[1] == 0 { c0 } else { 0 });
            Ret::default()
        });
        vec![this, c.word(0), out]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_4360,
        switch_node::construct(Ptr<NiSwitchNode>) -> Ptr<NiSwitchNode>
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NODE_CONSTRUCT, NI_ALLOC])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        e.register(NODE_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        vec![e.mem.alloc(0xcc)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_4400,
        switch_node::scalar_deleting_destructor(Ptr<NiSwitchNode>, u8) -> Ptr<NiSwitchNode>
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_FREE, NODE_DESTRUCT, NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        e.register(NI_FREE, |_, _| Ret::default());
        e.register(NODE_DESTRUCT, |_, _| Ret::default());
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        let this = e.mem.alloc(0xcc);
        e.mem.set_u32(this + 0xc0, 0x8888);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_4440,
        switch_node::attach_child(Ptr<NiSwitchNode>, u32, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NODE_ATTACH_CHILD, ARRAY_SET_AT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, c| {
        e.register(NODE_ATTACH_CHILD, |_, _| Ret::default());
        e.register(ARRAY_SET_SIZE, |_, _| Ret::default());
        e.register(ARRAY_SET_AT, |_, _| Ret::default());
        let vt = make_vtable(e);
        let this = make_switch(e, vt, &[], &[1], 1, -1);
        e.mem.set_u16(this + 0xc6, c.word(0) as u16);
        vec![this, 0x5000, 1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_44a0,
        switch_node::set_at(Ptr<NiSwitchNode>, u32, u32, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NODE_SET_AT, ARRAY_SET_AT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 3])])
    .setup(|e, c| {
        e.register(NODE_SET_AT, |_, _| Ret::default());
        e.register(ARRAY_SET_SIZE, |_, _| Ret::default());
        e.register(ARRAY_SET_AT, |_, _| Ret::default());
        let vt = make_vtable(e);
        let this = make_switch(e, vt, &[], &[1], 1, -1);
        vec![this, c.word(0), 0x5000, 0x6000]
    })
    .run()
    .assert_same();
}

#[test]
fn switch_node_passes_culling_bounds_and_cloning() {
    Diff::new(entry!(
        0x00a9_3ef0,
        switch_node::on_visible(Ptr<NiSwitchNode>, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[ARRAY_SET_AT, AV_CULL])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        e.register(ARRAY_SET_AT, |_, _| Ret::default());
        e.register(AV_CULL, |_, _| Ret::default());
        let vt = make_vtable(e);
        let c0 = make_child(e, vt, true, 0);
        let (idx, rev) = match c.word(0) {
            0 => (-1, 0),
            1 => (0, 4),
            _ => (0, 1),
        };
        let this = make_switch(e, vt, &[c0], &[rev], 3, idx);
        vec![this, 0x7777]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_3f90,
        switch_node::update_world_bound(Ptr<NiSwitchNode>)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NODE_UPDATE_WORLD_BOUND])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_null_bound(e);
        e.register(NODE_UPDATE_WORLD_BOUND, |_, _| Ret::default());
        let vt = make_vtable(e);
        let child = make_child(e, vt, c.word(0) == 1, 0);
        let (flags, idx) = match c.word(0) {
            0 => (0, 0),
            1 | 2 => (1, 0),
            _ => (1, -1),
        };
        let this = make_switch(e, vt, &[child], &[1], flags, idx);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_4040,
        switch_node::update_downward_pass(Ptr<NiSwitchNode>, u32, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        NODE_UPDATE_DOWNWARD,
        UPDATE_OBJECT_CONTROLLERS,
        ARRAY_SET_AT,
    ])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_null_bound(e);
        e.register(NODE_UPDATE_DOWNWARD, |_, _| Ret::default());
        e.register(UPDATE_OBJECT_CONTROLLERS, |_, _| Ret::default());
        e.register(ARRAY_SET_AT, |_, _| Ret::default());
        let vt = make_vtable(e);
        let child = make_child(e, vt, true, 0);
        let mode = c.word(0);
        let this = make_switch(
            e,
            vt,
            &[child],
            &[1],
            u16::from(mode != 0),
            if mode == 3 { -1 } else { 0 },
        );
        let data = e.mem.alloc(0x10);
        e.mem.set_f32(data, 5.25);
        e.mem.set_u8(data + 4, u8::from(mode == 1));
        vec![this, data, 7]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_4130,
        switch_node::update_selected_downward_pass(Ptr<NiSwitchNode>, u32, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[
        NODE_UPDATE_SELECTED,
        UPDATE_OBJECT_CONTROLLERS,
        ARRAY_SET_AT,
    ])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_null_bound(e);
        e.register(NODE_UPDATE_SELECTED, |_, _| Ret::default());
        e.register(UPDATE_OBJECT_CONTROLLERS, |_, _| Ret::default());
        e.register(ARRAY_SET_AT, |_, _| Ret::default());
        let vt = make_vtable(e);
        let child_flags = match c.word(0) {
            1 => 0,
            2 => 2,
            _ => 0x12,
        };
        let child = make_child(e, vt, true, child_flags);
        let this = make_switch(e, vt, &[child], &[1], u16::from(c.word(0) != 0), 0);
        e.mem.set_u32(this + 0x30, 8);
        let data = e.mem.alloc(0x10);
        e.mem.set_f32(data, 3.0);
        e.mem.set_u8(data + 4, 1);
        vec![this, data, 4]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_4220,
        switch_node::update_rigid_downward_pass(Ptr<NiSwitchNode>, u32, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NODE_UPDATE_RIGID, UPDATE_OBJECT_CONTROLLERS, ARRAY_SET_AT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_null_bound(e);
        e.register(NODE_UPDATE_RIGID, |_, _| Ret::default());
        e.register(UPDATE_OBJECT_CONTROLLERS, |_, _| Ret::default());
        e.register(ARRAY_SET_AT, |_, _| Ret::default());
        let vt = make_vtable(e);
        let child = make_child(e, vt, true, 2);
        let this = make_switch(e, vt, &[child], &[1], c.word(0) as u16, 0);
        let data = e.mem.alloc(0x10);
        e.mem.set_f32(data, 1.5);
        vec![this, data, 2]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_4300,
        switch_node::update_controllers(Ptr<NiSwitchNode>, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NODE_UPDATE_CONTROLLERS, UPDATE_OBJECT_CONTROLLERS])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        e.register(NODE_UPDATE_CONTROLLERS, |_, _| Ret::default());
        e.register(UPDATE_OBJECT_CONTROLLERS, |_, _| Ret::default());
        let vt = make_vtable(e);
        let child = make_child(e, vt, false, 0);
        let mode = c.word(0);
        let (flags, idx, kids) = match mode {
            0 => (0, 0, vec![child]),
            1 => (1, -1, vec![child]),
            2 => (1, 0, vec![0]),
            _ => (1, 0, vec![child]),
        };
        let this = make_switch(e, vt, &kids, &[1], flags, idx);
        vec![this, 0x3333]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_4550,
        switch_node::create_object() -> Ptr<NiSwitchNode>
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, NODE_CONSTRUCT, NI_ALLOC])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let ok = c.word(0) != 0;
        e.register_double(NI_NEW, move |e, a| {
            if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
        });
        e.register(NODE_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        vec![]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_4500,
        switch_node::create_clone(Ptr<NiSwitchNode>, u32) -> Ptr<NiSwitchNode>
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, NODE_CONSTRUCT, NI_ALLOC])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        object_world(e);
        e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(NODE_CONSTRUCT, |_, a| a[0].into_ret());
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        let vt = make_vtable(e);
        let this = make_switch(e, vt, &[], &[], 3, 2);
        let cloning = super::math_world::cloning_process(e);
        vec![this, cloning]
    })
    .goes_by_address(&[0x00b5_7ea0])
    .run()
    .assert_same();
}

#[test]
fn switch_node_equality_streaming_and_viewer_strings() {
    Diff::new(entry!(
        0x00a9_4000,
        switch_node::is_equal(Ptr<NiSwitchNode>, Ptr<NiSwitchNode>) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[MATRIX_EQ, POINT_DIFFERS])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .family(&engine_typed::dispatch::DISPATCH)
    .setup(|e, c| {
        object_world(e);
        let mode = c.word(0);
        e.register_double(MATRIX_EQ, move |_, _| u32::from(mode != 0).into_ret());
        e.register(POINT_DIFFERS, |_, _| 0u32.into_ret());
        let vt = make_vtable(e);
        let rtti = make_rtti(e, b"NiSwitchNode", 0);
        e.register_double(FAKE_SLOT_BASE + 8, move |_, _| rtti.into_ret());
        let a = make_switch(e, vt, &[], &[], 3, 1);
        let b = make_switch(
            e,
            vt,
            &[],
            &[],
            if mode == 2 { 2 } else { 3 },
            if mode == 1 { 0 } else { 1 },
        );
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_4570,
        switch_node::load_binary(Ptr<NiSwitchNode>, u32)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_world(e);
        register_stream_doubles(e);
        e.register(FAKE_READ, |e, a| {
            if a[2] == 2 {
                e.mem.set_u16(a[1], 1);
            } else if a[2] == 4 {
                e.mem.set_u32(a[1], 2);
            }
            a[2].into_ret()
        });
        let version = if c.word(0) != 0 {
            0x0a00_0102
        } else {
            0x0a00_0101
        };
        let stream = make_stream(e, version, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        e.mem.set_u16(stream + 0x284, 0x00c0);
        vec![
            super::math_world::stream_object(e, 0xcc, b"NiSwitchNode"),
            stream,
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_4610,
        switch_node::save_binary(Ptr<NiSwitchNode>, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NOTHING_STUB])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        object_world(e);
        register_stream_doubles(e);
        e.register(NOTHING_STUB, |_, _| Ret::default());
        e.register(FAKE_WRITE, |_, a| a[2].into_ret());
        e.register(FAKE_SAVE_LINK, |_, _| Ret::default());
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        let vt = make_vtable(e);
        vec![make_switch(e, vt, &[], &[], 3, 2), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_4680,
        switch_node::get_viewer_strings(Ptr<NiSwitchNode>, Ptr<NiTArray>)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[ARRAY_SET_AT, NI_ALLOC])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        object_world(e);
        all_viewer_doubles(e);
        let vt = make_vtable(e);
        let this = make_switch(e, vt, &[], &[], 1, 2);
        let strings = make_viewer_strings(e, 1, 4);
        vec![this, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
