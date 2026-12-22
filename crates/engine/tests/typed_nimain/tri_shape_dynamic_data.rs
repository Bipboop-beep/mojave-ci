//! Differential tests for `NiTriShapeDynamicData` (12 functions in `00a816a0`..`00a81910`).

use super::math_world::{
    all_viewer_doubles, make_rtti, make_stream, make_viewer_strings, object_world,
    register_stream_doubles,
};
use crate::configure::Configure;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{tri_shape_dynamic_data, NIMAIN};

const TRI_BASED_CONSTRUCT_DATA: u32 = 0x00a8_a920;
const TRI_BASED_DESTRUCT: u32 = 0x00a8_a990;
const GEOM_DATA_LOAD: u32 = 0x00a6_7ea0;
const GEOM_DATA_SAVE: u32 = 0x00a6_8520;
const BOUND_UNEQUAL: u32 = 0x00a9_26b0;
const MEM_MGR_FREE: u32 = 0x00aa_4060;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const FAKE_RTTI: u32 = 0x00ff_3360;
const FAKE_READ: u32 = 0x00ff_3364;
const FAKE_WRITE: u32 = 0x00ff_3368;
const FAKE_SAVE_LINK: u32 = 0x00ff_336c;

fn dyn_diff(diff: Diff) -> Diff {
    diff.family(&NIMAIN).control_words(&[MAIN_THREAD])
}

#[test]
fn tri_shape_dynamic_data_constructor_counts_and_equality() {
    Diff::new(entry!(
        0x00a8_1800,
        tri_shape_dynamic_data::get_rtti() -> Ptr
    ))
    .with(dyn_diff)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_16a0,
        tri_shape_dynamic_data::construct(
            Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32, u32
        ) -> Ptr
    ))
    .with(dyn_diff)
    .goes_by_address(&[TRI_BASED_CONSTRUCT_DATA])
    .setup(|e, _| {
        e.register(TRI_BASED_CONSTRUCT_DATA, |e, a| {
            e.mem.set_u16(a[0] + 0x40, a[8] as u16);
            a[0].into_ret()
        });
        let this = e.mem.alloc(0x5c);
        vec![this, 12, 0x100, 0x200, 0, 0, 1, 0, 7, 0x300, 10, 4]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_1710,
        tri_shape_dynamic_data::get_active_vertex_count(Ptr) -> u16
    ))
    .with(dyn_diff)
    .setup(|e, _| {
        let this = e.mem.alloc(0x5c);
        e.mem.set_u16(this + 0x58, 0x1234);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_1720,
        tri_shape_dynamic_data::get_active_triangle_count(Ptr) -> u16
    ))
    .with(dyn_diff)
    .setup(|e, _| {
        let this = e.mem.alloc(0x5c);
        e.mem.set_u16(this + 0x5a, 0x5678);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_1810,
        tri_shape_dynamic_data::set_active_vertex_count(Ptr, u32)
    ))
    .with(dyn_diff)
    .setup(|e, _| vec![e.mem.alloc(0x5c), 0x0003_0042])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_1820,
        tri_shape_dynamic_data::set_active_triangle_count(Ptr, u32)
    ))
    .with(dyn_diff)
    .setup(|e, _| vec![e.mem.alloc(0x5c), 0x0005_0019])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_1730,
        tri_shape_dynamic_data::get_strip_data(Ptr, u32, u32, u32, u32)
    ))
    .with(dyn_diff)
    .setup(|e, _| {
        let this = e.mem.alloc(0x5c);
        e.mem.set_u32(this + 0x48, 0x7777_0000);
        e.mem.set_u16(this + 0x5a, 9);
        let out = e.mem.alloc(0x10);
        vec![this, out, out + 4, out + 8, out + 0xc]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_17c0,
        tri_shape_dynamic_data::is_equal(Ptr, Ptr) -> bool
    ))
    .with(dyn_diff)
    .goes_by_address(&[BOUND_UNEQUAL])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        object_world(e);
        let rtti = make_rtti(e, b"NiTriShapeDynamicData", 0);
        e.register_double(FAKE_RTTI, move |_, _| rtti.into_ret());
        e.register(BOUND_UNEQUAL, |_, _| 0u32.into_ret());
        let vt = e.mem.alloc(0x10);
        e.mem.set_u32(vt + 8, FAKE_RTTI);
        let a = e.mem.alloc(0x5c);
        let b = e.mem.alloc(0x5c);
        e.mem.set_u32(a, vt);
        e.mem.set_u32(b, vt);
        e.mem.set_u16(a + 0x58, 10);
        e.mem
            .set_u16(b + 0x58, if c.word(0) == 1 { 11 } else { 10 });
        e.mem.set_u16(a + 0x5a, 5);
        e.mem.set_u16(b + 0x5a, if c.word(0) == 2 { 6 } else { 5 });
        if c.word(0) == 0 {
            e.mem.set_u32(a + 0x44, 3);
        }
        vec![a, b]
    })
    .run()
    .assert_same();
}

#[test]
fn tri_shape_dynamic_data_destructor_streaming_and_viewers() {
    Diff::new(entry!(
        0x00a8_1830,
        tri_shape_dynamic_data::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .with(dyn_diff)
    .goes_by_address(&[NI_FREE, TRI_BASED_DESTRUCT, NI_SIZED_DELETE])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        e.register(NI_FREE, |_, _| Ret::default());
        e.register(MEM_MGR_FREE, |_, _| Ret::default());
        e.register(TRI_BASED_DESTRUCT, |_, _| Ret::default());
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        vec![e.mem.alloc(0x5c), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_1850,
        tri_shape_dynamic_data::load_binary(Ptr, Ptr)
    ))
    .with(dyn_diff)
    .goes_by_address(&[GEOM_DATA_LOAD])
    .setup(|e, _| {
        object_world(e);
        register_stream_doubles(e);
        e.register(GEOM_DATA_LOAD, |_, _| Ret::default());
        let chunks = vec![
            0u16.to_le_bytes().to_vec(),  // m_usTriangles
            0u32.to_le_bytes().to_vec(),  // m_uiTriListLength
            vec![0],                      // has_list = 0
            0u16.to_le_bytes().to_vec(),  // shared_normals = 0
            11u16.to_le_bytes().to_vec(), // m_usActiveVertices
            7u16.to_le_bytes().to_vec(),  // m_usActiveTriangles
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
        vec![e.mem.alloc(0x5c), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_18b0,
        tri_shape_dynamic_data::save_binary(Ptr, Ptr)
    ))
    .with(dyn_diff)
    .goes_by_address(&[GEOM_DATA_SAVE])
    .setup(|e, _| {
        object_world(e);
        register_stream_doubles(e);
        e.register(GEOM_DATA_SAVE, |_, _| Ret::default());
        e.register(FAKE_WRITE, |_, a| a[2].into_ret());
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        let this = e.mem.alloc(0x5c);
        e.mem.set_u16(this + 0x58, 12);
        e.mem.set_u16(this + 0x5a, 8);
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a8_1910,
        tri_shape_dynamic_data::get_viewer_strings(Ptr, Ptr)
    ))
    .with(dyn_diff)
    .goes_by_address(&[ARRAY_SET_AT, NI_ALLOC])
    .setup(|e, _| {
        object_world(e);
        all_viewer_doubles(e);
        let this = e.mem.alloc(0x5c);
        e.mem.set_u16(this + 0x58, 4);
        e.mem.set_u16(this + 0x5a, 2);
        let strings = make_viewer_strings(e, 1, 4);
        vec![this, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
