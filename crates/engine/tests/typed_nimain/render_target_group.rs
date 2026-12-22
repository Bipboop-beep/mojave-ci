//! Differential tests for `NiRenderTargetGroup` (`gamebryo-031`, 21 functions).

use super::math_world::{all_viewer_doubles, make_viewer_strings, object_world};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{render_target_group, NIMAIN};

const RTG_RTTI: u32 = 0x0127_08ec;
const RTG_VTABLE: u32 = 0x0110_10ec;
const RTG_SIZE: u32 = 0x28;

const ARRAY_SET_AT: u32 = 0x0096_ae90;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;

const DATA_DELETE: u32 = 0x0351_1000;
const REF_DELETE: u32 = 0x0351_1010;
const RENDERER_MAX: u32 = 0x0351_1020;

fn setup_rtg_world(e: &mut Engine, max_buffers: u32, alloc_ok: bool) {
    object_world(e);
    all_viewer_doubles(e);
    e.map(0x0127_0000, 0x1000);
    e.mem.set_cstr(0x5151_0320, b"NiRenderTargetGroup");
    e.mem.set_u32(RTG_RTTI, 0x5151_0320);
    e.map(RTG_VTABLE & !0xfff, 0x1000);
    e.mem.set_u32(RTG_VTABLE + 0xa8, 0x00ee_8620);
    e.mem.set_u32(RTG_VTABLE + 0xac, 0x00ee_8690);
    e.mem.set_u32(RTG_VTABLE + 0xc4, 0x00ee_8460);
    e.register(DATA_DELETE, |_, _| Ret::default());
    e.register(REF_DELETE, |_, _| Ret::default());
    e.register_double(RENDERER_MAX, move |_, _| max_buffers.into_ret());
    e.register_double(NI_NEW, move |e, a| {
        if alloc_ok {
            e.mem.alloc(a[0]).into_ret()
        } else {
            0u32.into_ret()
        }
    });
    e.register(NI_SIZED_DELETE, |_, _| Ret::default());
}

fn make_counted_buffer(e: &mut Engine, count: u32, w: u32, h: u32, fmt: u32) -> u32 {
    let vt = e.mem.alloc(0x10);
    e.mem.set_u32(vt, DATA_DELETE);
    e.mem.set_u32(vt + 4, REF_DELETE);
    let buf = e.mem.alloc(0x18);
    e.mem.set_u32(buf, vt);
    e.mem.set_u32(buf + 4, count);
    e.mem.set_u32(buf + 8, w);
    e.mem.set_u32(buf + 0x0c, h);
    if fmt != 0 {
        let data = e.mem.alloc(0x10);
        e.mem.set_u32(data, vt);
        e.mem.set_u32(data + 0x0c, fmt);
        e.mem.set_u32(buf + 0x10, data);
    }
    buf
}

#[test]
fn render_target_group_lifecycle_and_rtti() {
    Diff::new(entry!(0x00ee_8530, render_target_group::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .run()
        .assert_same();

    Diff::new(entry!(0x00ee_8500, render_target_group::construct(Ptr) -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            setup_rtg_world(e, 4, true);
            let g = e.mem.alloc(RTG_SIZE);
            for off in (0..RTG_SIZE).step_by(4) {
                e.mem.set_u32(g + off, 0x5a5a_5a5a);
            }
            vec![g]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00ee_8560, render_target_group::destruct(Ptr)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            setup_rtg_world(e, 4, true);
            let g = e.mem.alloc(RTG_SIZE);
            if c.word(0) != 0 {
                let data = make_counted_buffer(e, 1, 0, 0, 0);
                e.mem.set_u32(g + 0x24, data);
                let ds = make_counted_buffer(e, 1, 640, 480, 0x15);
                e.mem.set_u32(g + 0x20, ds);
            }
            if c.word(1) != 0 {
                let b0 = make_counted_buffer(e, 2, 128, 64, 0x22);
                let b3 = make_counted_buffer(e, 1, 256, 128, 0x23);
                e.mem.set_u32(g + 0x0c, b0);
                e.mem.set_u32(g + 0x18, b3);
            }
            vec![g]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00ee_87e0,
        render_target_group::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_rtg_world(e, 4, true);
        let g = e.mem.alloc(RTG_SIZE);
        vec![g, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_8800,
        render_target_group::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, ARRAY_SET_AT])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_rtg_world(e, 4, true);
        let g = e.mem.alloc(RTG_SIZE);
        let strings = make_viewer_strings(e, if c.word(0) != 0 { 0 } else { 4 }, 4);
        vec![g, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}

#[test]
fn render_target_group_accessors_and_attach() {
    let make_group_case = |e: &mut Engine, mode: u32| -> u32 {
        setup_rtg_world(e, 4, true);
        let g = e.mem.alloc(RTG_SIZE);
        e.mem.set_u32(g, RTG_VTABLE);
        e.mem.set_u32(g + 0x1c, 2);
        e.mem.set_u8(g + 8, 0x2a);
        if mode >= 1 {
            let b0 = make_counted_buffer(e, 1, 800, 600, if mode == 2 { 0xf00d } else { 0 });
            e.mem.set_u32(g + 0x0c, b0);
            let ds = make_counted_buffer(e, 2, 1024, 768, if mode == 2 { 0xbeef } else { 0 });
            e.mem.set_u32(g + 0x20, ds);
        }
        g
    };

    Diff::new(entry!(0x00ee_8490, render_target_group::get_width(Ptr, u32) -> u32))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2])])
        .setup(move |e, c| vec![make_group_case(e, c.word(1)), c.word(0)])
        .run()
        .assert_same();

    Diff::new(entry!(0x00ee_84b0, render_target_group::get_height(Ptr, u32) -> u32))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2])])
        .setup(move |e, c| vec![make_group_case(e, c.word(1)), c.word(0)])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00ee_84d0,
        render_target_group::get_depth_stencil_width(Ptr) -> u32
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(move |e, c| vec![make_group_case(e, c.word(0))])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_84e0,
        render_target_group::get_depth_stencil_height(Ptr) -> u32
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(move |e, c| vec![make_group_case(e, c.word(0))])
    .run()
    .assert_same();

    Diff::new(entry!(0x00ee_84f0, render_target_group::get_buffer(Ptr, u32) -> u32))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1, 3])])
        .setup(move |e, c| vec![make_group_case(e, 2), c.word(0)])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00ee_8540,
        render_target_group::get_resolve_depth_buffer_mode(Ptr) -> u8
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .setup(move |e, _| vec![make_group_case(e, 0)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_8550,
        render_target_group::set_resolve_depth_buffer_mode(Ptr, u8)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 0xff])])
    .setup(move |e, c| vec![make_group_case(e, 0), c.word(0)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_85e0,
        render_target_group::get_pixel_format(Ptr, u32) -> u32
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2])])
    .setup(move |e, c| vec![make_group_case(e, c.word(1)), c.word(0)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_8600,
        render_target_group::get_depth_stencil_pixel_format(Ptr) -> u32
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(move |e, c| vec![make_group_case(e, c.word(0))])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_86e0,
        render_target_group::get_buffer_renderer_data(Ptr, u32) -> u32
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1, 2])])
    .setup(move |e, c| vec![make_group_case(e, c.word(1)), c.word(0)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_8700,
        render_target_group::get_depth_stencil_buffer_renderer_data(Ptr) -> u32
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(move |e, c| vec![make_group_case(e, c.word(0))])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_8460,
        render_target_group::set_renderer_data(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag, Input::Of(&[0, 0x1234_5678])])
    .setup(|e, c| {
        setup_rtg_world(e, 4, true);
        let g = e.mem.alloc(RTG_SIZE);
        if c.word(0) != 0 {
            let old = make_counted_buffer(e, 1, 0, 0, 0);
            e.mem.set_u32(g + 0x24, old);
        }
        vec![g, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_8620,
        render_target_group::attach_buffer(Ptr, Ptr, u32) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1, 2])])
    .setup(move |e, c| {
        let g = make_group_case(e, 1);
        let old_data = make_counted_buffer(e, 1, 0, 0, 0);
        e.mem.set_u32(g + 0x24, old_data);
        let new_buf = match c.word(1) {
            0 => 0,
            1 => e.mem.u32(g + 0x0c),
            _ => make_counted_buffer(e, 0, 320, 240, 0),
        };
        vec![g, new_buf, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_8690,
        render_target_group::attach_depth_stencil_buffer(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(move |e, c| {
        let g = make_group_case(e, 1);
        let new_ds = match c.word(0) {
            0 => 0,
            1 => e.mem.u32(g + 0x20),
            _ => make_counted_buffer(e, 0, 512, 512, 0),
        };
        vec![g, new_ds]
    })
    .run()
    .assert_same();
}

#[test]
fn render_target_group_factories() {
    Diff::new(entry!(
        0x00ee_8710,
        render_target_group::create_with_count(u32, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[1, 3, 5]), Input::Of(&[0, 2, 4])])
    .setup(|e, c| {
        setup_rtg_world(e, c.word(1), true);
        let renderer = if c.word(1) == 0 {
            0
        } else {
            let r = e.mem.alloc(8);
            let vt = e.mem.alloc(0x100);
            e.mem.set_u32(r, vt);
            e.mem.set_u32(vt + 0xd8, RENDERER_MAX);
            r
        };
        vec![c.word(0), renderer]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00ee_8760,
        render_target_group::create_with_buffer(Ptr, Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag, Input::Flag])
    .setup(|e, c| {
        let max_b = if c.word(0) == 2 { 1 } else { 0 };
        setup_rtg_world(e, max_b, true);
        let renderer = if c.word(0) == 0 {
            0
        } else {
            let r = e.mem.alloc(8);
            let vt = e.mem.alloc(0x100);
            e.mem.set_u32(r, vt);
            e.mem.set_u32(vt + 0xd8, RENDERER_MAX);
            r
        };
        let buf = if c.word(1) != 0 {
            make_counted_buffer(e, 0, 256, 256, 0)
        } else {
            0
        };
        let ds = if c.word(2) != 0 {
            make_counted_buffer(e, 0, 256, 256, 0)
        } else {
            0
        };
        vec![buf, renderer, ds]
    })
    .run()
    .assert_same();
}
