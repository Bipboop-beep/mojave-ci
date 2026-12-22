//! Differential tests for `NiTriShapeData` (14 functions in `00a7b630`..`00a7bd60`,
//! excluding `00a7b850` and `00a7b860`).

use super::math_world::{
    all_viewer_doubles, make_rtti, make_stream, make_viewer_strings, object_world,
    register_stream_doubles,
};
use crate::configure::Configure;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{tri_shape_data, NIMAIN};

const TRI_BASED_CONSTRUCT_DATA: u32 = 0x00a8_a920;
const TRI_BASED_DESTRUCT: u32 = 0x00a8_a990;
const GEOM_DATA_CONSTRUCT: u32 = 0x00a6_68f0;
const GEOM_DATA_LOAD: u32 = 0x00a6_7ea0;
const GEOM_DATA_SAVE: u32 = 0x00a6_8520;
const BOUND_UNEQUAL: u32 = 0x00a9_26b0;
const CONSTRUCT_ARRAY: u32 = 0x0040_1050;
const MEM_MGR_ALLOC: u32 = 0x00aa_3e40;
const MEM_MGR_FREE: u32 = 0x00aa_4060;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const FAKE_RTTI: u32 = 0x00ff_3350;
const FAKE_READ: u32 = 0x00ff_3354;
const FAKE_WRITE: u32 = 0x00ff_3358;
const FAKE_SAVE_LINK: u32 = 0x00ff_335c;

fn shape_diff(diff: Diff) -> Diff {
    diff.family(&NIMAIN).control_words(&[MAIN_THREAD])
}

#[test]
fn tri_shape_data_constructors_and_accessors() {
    Diff::new(entry!(
        0x00a7_b630,
        tri_shape_data::construct_with_arrays(
            Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32
        ) -> Ptr
    ))
    .with(shape_diff)
    .goes_by_address(&[TRI_BASED_CONSTRUCT_DATA])
    .setup(|e, _| {
        e.register(TRI_BASED_CONSTRUCT_DATA, |e, a| {
            e.mem.set_u16(a[0] + 0x40, a[8] as u16);
            a[0].into_ret()
        });
        let this = e.mem.alloc(0x58);
        vec![this, 8, 0x100, 0x200, 0, 0, 1, 0, 5, 0x300]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_b690,
        tri_shape_data::construct_default(Ptr) -> Ptr
    ))
    .with(shape_diff)
    .goes_by_address(&[GEOM_DATA_CONSTRUCT])
    .setup(|e, _| {
        super::math_world::object_world(e);
        e.register(GEOM_DATA_CONSTRUCT, |_, a| a[0].into_ret());
        vec![e.mem.alloc(0x58)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_b6c0,
        tri_shape_data::replace_triangles(Ptr, u32, u32)
    ))
    .with(shape_diff)
    .goes_by_address(&[NI_FREE])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        e.register(NI_FREE, |_, _| Ret::default());
        let this = e.mem.alloc(0x58);
        let (old, new) = match c.word(0) {
            0 => (0, 0x2000),
            1 => (0x2000, 0x2000),
            _ => (0x1000, 0x2000),
        };
        e.mem.set_u32(this + 0x48, old);
        vec![this, 0x0001_0004, new]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_b700,
        tri_shape_data::set_triangles(Ptr, u32, u32)
    ))
    .with(shape_diff)
    .setup(|e, _| vec![e.mem.alloc(0x58), 0x0002_0007, 0x4000])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_b720,
        tri_shape_data::get_triangle_indices(Ptr, u32, Ptr, Ptr, Ptr)
    ))
    .with(shape_diff)
    .inputs(&[Input::Of(&[0, 1, 0x0001_0001])])
    .setup(|e, c| {
        let this = e.mem.alloc(0x58);
        let list = e.mem.alloc(16);
        for (i, v) in [10u16, 20, 30, 40, 50, 60].into_iter().enumerate() {
            e.mem.set_u16(list + 2 * i as u32, v);
        }
        e.mem.set_u32(this + 0x48, list);
        let out = e.mem.alloc(6);
        vec![this, c.word(0), out, out + 2, out + 4]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_b760,
        tri_shape_data::get_strip_data(Ptr, u32, u32, u32, u32)
    ))
    .with(shape_diff)
    .setup(|e, _| {
        let this = e.mem.alloc(0x58);
        e.mem.set_u16(this + 0x40, 6);
        e.mem.set_u32(this + 0x48, 0x5555_0000);
        let out = e.mem.alloc(0x10);
        vec![this, out, out + 4, out + 8, out + 0xc]
    })
    .run()
    .assert_same();
}

#[test]
fn tri_shape_data_equality_blocks_and_destructors() {
    Diff::new(entry!(
        0x00a7_b7e0,
        tri_shape_data::is_equal(Ptr, Ptr) -> bool
    ))
    .with(shape_diff)
    .goes_by_address(&[BOUND_UNEQUAL])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        object_world(e);
        let rtti = make_rtti(e, b"NiTriShapeData", 0);
        e.register_double(FAKE_RTTI, move |_, _| rtti.into_ret());
        e.register(BOUND_UNEQUAL, |_, _| 0u32.into_ret());
        let vt = e.mem.alloc(0x10);
        e.mem.set_u32(vt + 8, FAKE_RTTI);
        let a = e.mem.alloc(0x58);
        let b = e.mem.alloc(0x58);
        e.mem.set_u32(a, vt);
        e.mem.set_u32(b, vt);
        e.mem.set_u16(a + 0x40, 3);
        e.mem.set_u16(b + 0x40, if c.word(0) == 0 { 2 } else { 3 });
        let la = e.mem.alloc(16);
        let lb = e.mem.alloc(16);
        for i in 0..5u16 {
            e.mem.set_u16(la + 2 * u32::from(i), 10 + i);
            e.mem.set_u16(lb + 2 * u32::from(i), 10 + i);
        }
        e.mem.set_u32(a + 0x44, 5);
        e.mem.set_u32(b + 0x44, if c.word(0) == 1 { 4 } else { 5 });
        if c.word(0) == 2 {
            e.mem.set_u16(lb, 99); // mismatch in 4-byte chunk
        } else if c.word(0) == 3 {
            e.mem.set_u16(lb + 8, 99); // mismatch in trailing 2 bytes
        }
        e.mem.set_u32(a + 0x48, la);
        e.mem.set_u32(b + 0x48, lb);
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_b870,
        tri_shape_data::construct_shared_normal_entry(Ptr) -> Ptr
    ))
    .with(shape_diff)
    .setup(|e, _| {
        let entry = e.mem.alloc(8);
        e.mem.set_u32(entry, 0xffff_ffff);
        e.mem.set_u32(entry + 4, 0xdead_beef);
        vec![entry]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_b880,
        tri_shape_data::delete_sna_memory_block(Ptr, u32) -> Ptr
    ))
    .with(shape_diff)
    .goes_by_address(&[NI_FREE])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        e.register(NI_FREE, |_, _| Ret::default());
        e.register(MEM_MGR_FREE, |_, _| Ret::default());
        let b1 = e.mem.alloc(0x14);
        e.mem.set_u32(b1, 0x1111);
        if c.word(0) & 2 != 0 {
            let b2 = e.mem.alloc(0x14);
            e.mem.set_u32(b2, 0x2222);
            e.mem.set_u32(b1 + 0x10, b2);
        }
        vec![b1, c.word(0) & 1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a7_b8c0, tri_shape_data::destruct(Ptr)))
        .with(shape_diff)
        .goes_by_address(&[NI_FREE, TRI_BASED_DESTRUCT])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            e.register(NI_FREE, |_, _| Ret::default());
            e.register(MEM_MGR_FREE, |_, _| Ret::default());
            e.register(TRI_BASED_DESTRUCT, |_, _| Ret::default());
            let this = e.mem.alloc(0x58);
            if c.word(0) != 0 {
                e.mem.set_u32(this + 0x48, 0x3000);
                let b1 = e.mem.alloc(0x14);
                let b2 = e.mem.alloc(0x14);
                e.mem.set_u32(b1, 0x4000);
                e.mem.set_u32(b2, 0x5000);
                e.mem.set_u32(b1 + 0x10, b2);
                e.mem.set_u32(this + 0x54, b1);
                e.mem.set_u32(this + 0x4c, 0x6000);
            }
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a7_b920,
        tri_shape_data::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .with(shape_diff)
    .goes_by_address(&[NI_FREE, TRI_BASED_DESTRUCT, NI_SIZED_DELETE])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        e.register(NI_FREE, |_, _| Ret::default());
        e.register(MEM_MGR_FREE, |_, _| Ret::default());
        e.register(TRI_BASED_DESTRUCT, |_, _| Ret::default());
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        vec![e.mem.alloc(0x58), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn tri_shape_data_streaming_and_viewer_strings() {
    Diff::new(entry!(0x00a7_b940, tri_shape_data::load_binary(Ptr, Ptr)))
        .with(shape_diff)
        .goes_by_address(&[GEOM_DATA_LOAD, NI_ALLOC, CONSTRUCT_ARRAY])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            object_world(e);
            register_stream_doubles(e);
            e.register(GEOM_DATA_LOAD, |_, _| Ret::default());
            e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(2)).into_ret());
            e.register(MEM_MGR_ALLOC, |e, a| e.mem.alloc(a[1].max(4)).into_ret());
            e.register(CONSTRUCT_ARRAY, |e, a| {
                for i in 0..a[2] {
                    let elem = a[0] + i * a[1];
                    e.mem.set_u16(elem, 0);
                    e.mem.set_u32(elem + 4, 0);
                }
                Ret::default()
            });
            let mode = c.word(0);
            let chunks: Vec<Vec<u8>> = match mode {
                // Old version (< 0x0a000111): no presence byte, 1 triangle, 0 shared normals.
                0 => vec![
                    1u16.to_le_bytes().to_vec(), // m_usTriangles (base)
                    3u32.to_le_bytes().to_vec(), // m_uiTriListLength
                    vec![1, 0, 2, 0, 3, 0],      // tri list
                    0u16.to_le_bytes().to_vec(), // shared normals count = 0
                ],
                // Modern version, has_list = 0, shared normals = 0.
                1 => vec![
                    0u16.to_le_bytes().to_vec(),
                    3u32.to_le_bytes().to_vec(),
                    vec![0],
                    0u16.to_le_bytes().to_vec(),
                ],
                // Modern version, has_list = 1, length = 0, shared normals = 2 with block growth + empty entry.
                _ => vec![
                    1u16.to_le_bytes().to_vec(),
                    0u32.to_le_bytes().to_vec(),
                    vec![1],
                    2u16.to_le_bytes().to_vec(), // shared normals count = 2 (initial block holds 2)
                    3u16.to_le_bytes().to_vec(), // entry 0 wants 3 -> allocates doubled block (cap 4)
                    vec![7, 0, 8, 0, 9, 0],
                    0u16.to_le_bytes().to_vec(), // entry 1 has 0 indices
                ],
            };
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
            let version = if mode == 0 { 0x0a00_0110 } else { 0x0a00_0111 };
            let stream = make_stream(e, version, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![e.mem.alloc(0x58), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_bbe0, tri_shape_data::save_binary(Ptr, Ptr)))
        .with(shape_diff)
        .goes_by_address(&[GEOM_DATA_SAVE])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            object_world(e);
            register_stream_doubles(e);
            e.register(GEOM_DATA_SAVE, |_, _| Ret::default());
            e.register(FAKE_WRITE, |_, a| a[2].into_ret());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            let this = e.mem.alloc(0x58);
            if c.word(0) != 0 {
                let list = e.mem.alloc(6);
                e.mem.set_u16(this + 0x40, 1);
                e.mem.set_u32(this + 0x44, 3);
                e.mem.set_u32(this + 0x48, list);
                let shared = e.mem.alloc(16);
                let idx0 = e.mem.alloc(4);
                e.mem.set_u16(shared, 2);
                e.mem.set_u32(shared + 4, idx0);
                e.mem.set_u16(shared + 8, 0);
                e.mem.set_u32(this + 0x4c, shared);
                e.mem.set_u16(this + 0x50, 2);
            }
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a7_bd60,
        tri_shape_data::get_viewer_strings(Ptr, Ptr)
    ))
    .with(shape_diff)
    .goes_by_address(&[ARRAY_SET_AT, NI_ALLOC])
    .setup(|e, _| {
        object_world(e);
        all_viewer_doubles(e);
        let this = e.mem.alloc(0x58);
        e.mem.set_u32(this + 0x44, 9);
        e.mem.set_u32(this + 0x48, 0x8000);
        let strings = make_viewer_strings(e, 1, 4);
        vec![this, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
