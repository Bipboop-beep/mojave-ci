//! Differential tests for `NiFloatsExtraData` (`00a89000`..`00a89280`).

use super::math_world::{
    absorb_net_reads, all_viewer_doubles, make_pointer_map, make_stream, make_viewer_strings,
    object_world, register_stream_doubles, ROUNDING_BY_THREAD,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{floats_extra_data, NIMAIN};

const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const SCENE_NOTHING: u32 = 0x00a8_9af0;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const FAKE_READ: u32 = 0x00ff_2380;
const FAKE_WRITE: u32 = 0x00ff_2384;
const FAKE_SAVE_LINK: u32 = 0x00ff_2388;

fn make_floats(e: &mut Engine, values: &[u32]) -> u32 {
    let this = e.mem.alloc(0x14);
    let array = e.mem.alloc((values.len().max(1) * 4) as u32);
    for (i, &v) in values.iter().enumerate() {
        e.mem.set_u32(array + 4 * i as u32, v);
    }
    e.mem.set_u32(this + 0x0c, values.len() as u32);
    e.mem.set_u32(this + 0x10, array);
    this
}

#[test]
fn floats_extra_data_accessors_rtti_factory_and_destructor() {
    Diff::new(entry!(0x00a8_9120, floats_extra_data::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a8_9000,
        floats_extra_data::set_value(Ptr, u32, f32) -> bool
    ))
    .family(&NIMAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0x40f0_0000, 0x7f80_0001]),
    ])
    .setup(|e, c| {
        let this = make_floats(e, &[1.0f32.to_bits(), 2.0f32.to_bits()]);
        vec![this, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_9020,
        floats_extra_data::get_value(Ptr, u32) -> f32
    ))
    .family(&NIMAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let this = make_floats(e, &[0x7f80_0001, (-2.5f32).to_bits()]);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_9190,
        floats_extra_data::create_object() -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_world(e);
        let ok = c.word(0) != 0;
        e.register_double(NI_NEW, move |e, a| {
            if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
        });
        vec![]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_91d0,
        floats_extra_data::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_FREE, NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_world(e);
        e.register(NI_FREE, |_, _| Ret::default());
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        vec![make_floats(e, &[3.0f32.to_bits()]), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn floats_extra_data_copy_clone_equality_save_and_viewer_strings() {
    Diff::new(entry!(
        0x00a8_9040,
        floats_extra_data::copy_members(Ptr, Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC, 0x00b5_7ea0])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        object_world(e);
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        let this = make_floats(e, &[1.0f32.to_bits(), 0x7f80_0001, (-4.5f32).to_bits()]);
        match c.word(0) {
            1 => e.mem.set_u32(this + 0x0c, 0),
            2 => e.mem.set_u32(this + 0x10, 0),
            _ => (),
        }
        let clone = e.mem.alloc(0x14);
        e.mem.set_u32(clone + 0x0c, 9);
        e.mem.set_u32(clone + 0x10, 0xdead);
        let cloning = e.mem.alloc(0x10);
        let pmap = make_pointer_map(e, &[]);
        e.mem.set_u32(cloning, pmap);
        e.mem.set_u32(cloning + 4, pmap);
        vec![this, clone, cloning]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_9130,
        floats_extra_data::create_clone(Ptr, Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW, NI_ALLOC, 0x00b5_7ea0])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        object_world(e);
        e.register(NI_NEW, |e, a| e.mem.alloc(a[0]).into_ret());
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(1)).into_ret());
        let this = make_floats(e, &[4.0f32.to_bits(), (-1.25f32).to_bits()]);
        let cloning = e.mem.alloc(0x10);
        let pmap = make_pointer_map(e, &[]);
        e.mem.set_u32(cloning, pmap);
        e.mem.set_u32(cloning + 4, pmap);
        vec![this, cloning]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_90b0,
        floats_extra_data::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, c| {
        let this = make_floats(e, &[1.0f32.to_bits(), 2.0f32.to_bits()]);
        if c.word(0) == 0 {
            return vec![this, 0];
        }
        let other = make_floats(e, &[1.0f32.to_bits(), 2.0f32.to_bits()]);
        match c.word(0) {
            1 => (),
            2 => e.mem.set_u32(other + 0x0c, 1),
            3 => e.mem.set_f32(e.mem.u32(other + 0x10) + 4, 2.5),
            4 => e.mem.set_u32(other + 0x10, 0),
            5 => e.mem.set_u32(this + 0x10, 0),
            6 => {
                e.mem.set_u32(this + 0x10, 0);
                e.mem.set_u32(other + 0x10, 0);
            }
            _ => {
                e.mem.set_u32(e.mem.u32(this + 0x10), 0x7fc0_0000);
                e.mem.set_u32(e.mem.u32(other + 0x10), 0x7fc0_0000);
            }
        }
        vec![this, other]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_9210,
        floats_extra_data::save_binary(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[SCENE_NOTHING])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        object_world(e);
        register_stream_doubles(e);
        e.register(SCENE_NOTHING, |_, _| Ret::default());
        e.register(FAKE_WRITE, |_, a| a[2].into_ret());
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        absorb_net_reads(e, stream);
        let this = make_floats(e, &[1.0f32.to_bits(), 2.0f32.to_bits()]);
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_9280,
        floats_extra_data::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[STRINGS_SET_AT, NI_ALLOC])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_world(e);
        all_viewer_doubles(e);
        let this = make_floats(e, &[0.5f32.to_bits(), 1.5f32.to_bits(), 0x7f80_0001]);
        let strings = make_viewer_strings(e, if c.word(0) == 0 { 4 } else { 8 }, 4);
        if c.word(0) == 0 {
            let toggle = std::rc::Rc::new(std::cell::Cell::new(0u32));
            let t = toggle.clone();
            e.register_double(NI_ALLOC, move |e, a| {
                let n = t.get();
                t.set(n + 1);
                if n == 5 { 0 } else { e.mem.alloc(a[0].max(1)) }.into_ret()
            });
        }
        vec![this, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
