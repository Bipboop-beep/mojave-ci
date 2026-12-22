//! Differential tests for `NiTriStripsDynamicData` (9 functions in `00a923c0`..`00a92590`,
//! excluding `00a923b0` and `00a92470`).

use super::math_world::{
    all_viewer_doubles, make_rtti, make_stream, make_viewer_strings, object_world,
    register_stream_doubles,
};
use crate::configure::Configure;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{tri_strips_dynamic_data, NIMAIN};

const TRI_STRIPS_DATA_DEFAULT: u32 = 0x00a7_5e20;
const TRI_BASED_DESTRUCT: u32 = 0x00a8_a990;
const GEOM_DATA_LOAD: u32 = 0x00a6_7ea0;
const GEOM_DATA_SAVE: u32 = 0x00a6_8520;
const BOUND_UNEQUAL: u32 = 0x00a9_26b0;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const FAKE_RTTI: u32 = 0x00ff_33a0;
const FAKE_GET_GROUP: u32 = 0x00ff_33a4;
const FAKE_READ: u32 = 0x00ff_33a8;
const FAKE_WRITE: u32 = 0x00ff_33ac;
const FAKE_SAVE_LINK: u32 = 0x00ff_33b0;

fn sdd_diff(diff: Diff) -> Diff {
    diff.family(&NIMAIN).control_words(&[MAIN_THREAD])
}

#[test]
fn tri_strips_dynamic_data_factory_accessors_and_equality() {
    Diff::new(entry!(
        0x00a9_23f0,
        tri_strips_dynamic_data::create_object() -> Ptr
    ))
    .with(sdd_diff)
    .goes_by_address(&[NI_NEW, TRI_STRIPS_DATA_DEFAULT])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let ok = c.word(0) != 0;
        e.register_double(NI_NEW, move |e, a| {
            if ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
        });
        e.register(TRI_STRIPS_DATA_DEFAULT, |_, a| a[0].into_ret());
        vec![]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_23c0,
        tri_strips_dynamic_data::get_strip_data(Ptr, u32, u32, u32, u32)
    ))
    .with(sdd_diff)
    .setup(|e, _| {
        let this = e.mem.alloc(0x54);
        e.mem.set_u32(this + 0x48, 0x1111_0000);
        e.mem.set_u32(this + 0x4c, 0x2222_0000);
        e.mem.set_u16(this + 0x52, 6);
        let out = e.mem.alloc(0x10);
        e.mem.set_u32(out, 0xffff_ffff);
        vec![this, out, out + 4, out + 8, out + 0xc]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_2480,
        tri_strips_dynamic_data::set_active_vertex_count(Ptr, u32)
    ))
    .with(sdd_diff)
    .setup(|e, _| vec![e.mem.alloc(0x54), 0x0007_002a])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_2490,
        tri_strips_dynamic_data::set_active_triangle_count(Ptr, u16)
    ))
    .with(sdd_diff)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let this = e.mem.alloc(0x54);
        let lengths = e.mem.alloc(4);
        e.mem.set_u16(lengths, 9);
        e.mem.set_u16(this + 0x44, c.word(0) as u16);
        e.mem.set_u32(this + 0x48, lengths);
        vec![this, 6]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_2430,
        tri_strips_dynamic_data::is_equal(Ptr, Ptr) -> bool
    ))
    .with(sdd_diff)
    .goes_by_address(&[BOUND_UNEQUAL])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        object_world(e);
        let rtti = make_rtti(e, b"NiTriStripsDynamicData", 0);
        e.register_double(FAKE_RTTI, move |_, _| rtti.into_ret());
        e.register(BOUND_UNEQUAL, |_, _| 0u32.into_ret());
        let vt = e.mem.alloc(0x10);
        e.mem.set_u32(vt + 8, FAKE_RTTI);
        let a = e.mem.alloc(0x54);
        let b = e.mem.alloc(0x54);
        e.mem.set_u32(a, vt);
        e.mem.set_u32(b, vt);
        e.mem.set_u16(a + 0x50, 10);
        e.mem
            .set_u16(b + 0x50, if c.word(0) == 1 { 11 } else { 10 });
        e.mem.set_u16(a + 0x52, 4);
        e.mem.set_u16(b + 0x52, if c.word(0) == 2 { 5 } else { 4 });
        if c.word(0) == 0 {
            e.mem.set_u16(a + 0x44, 1);
        }
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn tri_strips_dynamic_data_destructor_streaming_and_viewers() {
    Diff::new(entry!(
        0x00a9_24b0,
        tri_strips_dynamic_data::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .with(sdd_diff)
    .goes_by_address(&[NI_FREE, NI_SIZED_DELETE, TRI_BASED_DESTRUCT])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        object_world(e);
        e.mem.set_u32(0x011f_4780, 0);
        e.register(NI_FREE, |_, _| Ret::default());
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        e.register(TRI_BASED_DESTRUCT, |_, _| Ret::default());
        vec![e.mem.alloc(0x54), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_24d0,
        tri_strips_dynamic_data::load_binary(Ptr, Ptr)
    ))
    .with(sdd_diff)
    .goes_by_address(&[GEOM_DATA_LOAD])
    .setup(|e, _| {
        object_world(e);
        register_stream_doubles(e);
        e.register(GEOM_DATA_LOAD, |_, _| Ret::default());
        e.register(FAKE_GET_GROUP, |_, _| 0u32.into_ret());
        let vt = e.mem.alloc(0x88);
        e.mem.set_u32(vt + 0x80, FAKE_GET_GROUP);
        let chunks = vec![
            0u16.to_le_bytes().to_vec(), // m_usTriangles
            0u16.to_le_bytes().to_vec(), // m_usStrips = 0
            9u16.to_le_bytes().to_vec(), // m_usActiveVertices
            5u16.to_le_bytes().to_vec(), // m_usActiveTriangles
        ];
        let iter = std::rc::Rc::new(std::cell::RefCell::new(chunks.into_iter()));
        let it = iter.clone();
        e.register_double(FAKE_READ, move |e, a| {
            let chunk = it
                .borrow_mut()
                .next()
                .unwrap_or_else(|| vec![0; a[2] as usize]);
            e.mem.write(a[1], &chunk);
            (chunk.len() as u32).into_ret()
        });
        let stream = make_stream(e, 0x0a00_0111, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        let this = e.mem.alloc(0x54);
        e.mem.set_u32(this, vt);
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_2530,
        tri_strips_dynamic_data::save_binary(Ptr, Ptr)
    ))
    .with(sdd_diff)
    .goes_by_address(&[GEOM_DATA_SAVE])
    .setup(|e, _| {
        object_world(e);
        register_stream_doubles(e);
        e.register(GEOM_DATA_SAVE, |_, _| Ret::default());
        e.register(FAKE_WRITE, |_, a| a[2].into_ret());
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        let this = e.mem.alloc(0x54);
        e.mem.set_u16(this + 0x50, 8);
        e.mem.set_u16(this + 0x52, 4);
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a9_2590,
        tri_strips_dynamic_data::get_viewer_strings(Ptr, Ptr)
    ))
    .with(sdd_diff)
    .goes_by_address(&[ARRAY_SET_AT, NI_ALLOC])
    .setup(|e, _| {
        object_world(e);
        all_viewer_doubles(e);
        let this = e.mem.alloc(0x54);
        e.mem.set_u16(this + 0x50, 3);
        e.mem.set_u16(this + 0x52, 4);
        let strings = make_viewer_strings(e, 1, 4);
        vec![this, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
