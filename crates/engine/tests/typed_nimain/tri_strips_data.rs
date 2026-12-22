//! Differential tests for `NiTriStripsData` (9 functions in `00a75f40`..`00a76430`,
//! excluding `00a75e40`, `00a75f10`, `00a75f20`, `00a75f30`).

use super::math_world::{
    all_viewer_doubles, make_rtti, make_stream, make_viewer_strings, object_world,
    register_stream_doubles,
};
use crate::configure::Configure;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{tri_strips_data, NIMAIN};

const TRI_BASED_DESTRUCT: u32 = 0x00a8_a990;
const OBJECT_GROUP_DESTRUCT: u32 = 0x00a8_a670;
const GEOM_DATA_LOAD: u32 = 0x00a6_7ea0;
const GEOM_DATA_SAVE: u32 = 0x00a6_8520;
const BOUND_UNEQUAL: u32 = 0x00a9_26b0;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const ARRAY_SET_AT: u32 = 0x0096_ae90;
const FAKE_RTTI: u32 = 0x00ff_3380;
const FAKE_GET_GROUP: u32 = 0x00ff_3384;
const FAKE_READ: u32 = 0x00ff_3388;
const FAKE_WRITE: u32 = 0x00ff_338c;
const FAKE_SAVE_LINK: u32 = 0x00ff_3390;

fn sd_diff(diff: Diff) -> Diff {
    diff.family(&NIMAIN).control_words(&[MAIN_THREAD])
}

#[test]
fn tri_strips_data_accessors_equality_replace_and_destructors() {
    Diff::new(entry!(
        0x00a7_5f40,
        tri_strips_data::get_strip_data(Ptr, u32, u32, u32, u32)
    ))
    .with(sd_diff)
    .setup(|e, _| {
        let this = e.mem.alloc(0x50);
        e.mem.set_u16(this + 0x40, 5);
        e.mem.set_u16(this + 0x44, 2);
        e.mem.set_u32(this + 0x48, 0x1000);
        e.mem.set_u32(this + 0x4c, 0x2000);
        let out = e.mem.alloc(0x10);
        vec![this, out, out + 4, out + 8, out + 0xc]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_5f80,
        tri_strips_data::is_equal(Ptr, Ptr) -> bool
    ))
    .with(sd_diff)
    .goes_by_address(&[BOUND_UNEQUAL])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        object_world(e);
        let rtti = make_rtti(e, b"NiTriStripsData", 0);
        e.register_double(FAKE_RTTI, move |_, _| rtti.into_ret());
        e.register(BOUND_UNEQUAL, |_, _| 0u32.into_ret());
        let vt = e.mem.alloc(0x10);
        e.mem.set_u32(vt + 8, FAKE_RTTI);
        let a = e.mem.alloc(0x50);
        let b = e.mem.alloc(0x50);
        e.mem.set_u32(a, vt);
        e.mem.set_u32(b, vt);
        e.mem.set_u16(a + 0x40, 2);
        e.mem.set_u16(b + 0x40, if c.word(0) == 0 { 1 } else { 2 });
        e.mem.set_u16(a + 0x44, 2);
        e.mem.set_u16(b + 0x44, if c.word(0) == 1 { 1 } else { 2 });
        let la = e.mem.alloc(8);
        let lb = e.mem.alloc(8);
        e.mem.set_u16(la, 3);
        e.mem.set_u16(la + 2, 3);
        e.mem.set_u16(lb, 3);
        e.mem.set_u16(lb + 2, if c.word(0) == 2 { 4 } else { 3 });
        let sa = e.mem.alloc(16);
        let sb = e.mem.alloc(16);
        for i in 0..6u16 {
            e.mem.set_u16(sa + 2 * u32::from(i), 10 + i);
            e.mem.set_u16(sb + 2 * u32::from(i), 10 + i);
        }
        if c.word(0) == 3 {
            e.mem.set_u16(sb + 10, 99);
        }
        e.mem.set_u32(a + 0x48, la);
        e.mem.set_u32(b + 0x48, lb);
        e.mem.set_u32(a + 0x4c, sa);
        e.mem.set_u32(b + 0x4c, sb);
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_6020,
        tri_strips_data::get_block_allocation_size(Ptr) -> u32
    ))
    .with(sd_diff)
    .family(&engine_core::typed::leaf::LEAVES)
    .setup(|e, _| {
        let this = e.mem.alloc(0x50);
        e.mem.set_u16(this + 0x08, 4);
        e.mem.set_u16(this + 0x40, 3);
        e.mem.set_u16(this + 0x44, 2);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a7_6040, tri_strips_data::destruct(Ptr)))
        .with(sd_diff)
        .goes_by_address(&[
            NI_FREE,
            OBJECT_GROUP_DESTRUCT,
            NI_SIZED_DELETE,
            TRI_BASED_DESTRUCT,
        ])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            object_world(e);
            e.register(NI_FREE, |_, _| Ret::default());
            e.register(OBJECT_GROUP_DESTRUCT, |_, _| Ret::default());
            e.register(NI_SIZED_DELETE, |_, _| Ret::default());
            e.register(TRI_BASED_DESTRUCT, |_, _| Ret::default());
            let group = if c.word(0) == 0 {
                0
            } else {
                let g = e.mem.alloc(0x10);
                e.mem.set_u32(g + 0x0c, if c.word(0) == 1 { 3 } else { 2 });
                g
            };
            // `NiGeometryData::GetGroup` reads the global group pointer at `011f4780`.
            e.mem.set_u32(0x011f_4780, group);
            let this = e.mem.alloc(0x50);
            e.mem.set_u32(this + 0x48, 0x1111);
            e.mem.set_u32(this + 0x4c, 0x2222);
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a7_60c0,
        tri_strips_data::replace_strips(Ptr, u32, u32, u32)
    ))
    .with(sd_diff)
    .goes_by_address(&[NI_FREE, OBJECT_GROUP_DESTRUCT, NI_SIZED_DELETE])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        e.register(NI_FREE, |_, _| Ret::default());
        e.register(OBJECT_GROUP_DESTRUCT, |_, _| Ret::default());
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        let mode = c.word(0);
        let group = if mode >= 2 {
            let g = e.mem.alloc(0x10);
            e.mem.set_u32(g + 0x0c, if mode == 2 { 3 } else { 2 });
            g
        } else {
            0
        };
        e.register_double(FAKE_GET_GROUP, move |_, _| group.into_ret());
        let vt = e.mem.alloc(0x88);
        e.mem.set_u32(vt + 0x80, FAKE_GET_GROUP);
        let this = e.mem.alloc(0x50);
        e.mem.set_u32(this, vt);
        let new_lengths = e.mem.alloc(8);
        e.mem.set_u16(new_lengths, 4);
        e.mem.set_u16(new_lengths + 2, 5);
        let new_lists = e.mem.alloc(20);
        if mode == 0 {
            // Same pointers: nothing freed.
            e.mem.set_u32(this + 0x48, new_lengths);
            e.mem.set_u32(this + 0x4c, new_lists);
        } else {
            e.mem.set_u32(this + 0x48, 0x3333);
            e.mem.set_u32(this + 0x4c, 0x4444);
        }
        vec![this, 2, new_lengths, new_lists]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_61a0,
        tri_strips_data::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .with(sd_diff)
    .goes_by_address(&[NI_FREE, NI_SIZED_DELETE, TRI_BASED_DESTRUCT])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        object_world(e);
        e.mem.set_u32(0x011f_4780, 0);
        e.register(NI_FREE, |_, _| Ret::default());
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        e.register(TRI_BASED_DESTRUCT, |_, _| Ret::default());
        vec![e.mem.alloc(0x50), c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn tri_strips_data_streaming_and_viewer_strings() {
    Diff::new(entry!(0x00a7_61c0, tri_strips_data::load_binary(Ptr, Ptr)))
        .with(sd_diff)
        .goes_by_address(&[GEOM_DATA_LOAD, NI_ALLOC])
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            object_world(e);
            register_stream_doubles(e);
            e.register(GEOM_DATA_LOAD, |_, _| Ret::default());
            e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(2)).into_ret());
            let mode = c.word(0);
            let group = if mode == 3 {
                let g = e.mem.alloc(0x10);
                let arena = e.mem.alloc(0x100);
                e.mem.set_u32(g + 8, arena);
                e.mem.set_u32(g + 0x0c, 1);
                g
            } else {
                0
            };
            e.register_double(FAKE_GET_GROUP, move |_, _| group.into_ret());
            let vt = e.mem.alloc(0x88);
            e.mem.set_u32(vt + 0x80, FAKE_GET_GROUP);
            let chunks: Vec<Vec<u8>> = match mode {
                0 => vec![0u16.to_le_bytes().to_vec(), 0u16.to_le_bytes().to_vec()],
                1 => vec![
                    1u16.to_le_bytes().to_vec(),
                    2u16.to_le_bytes().to_vec(),
                    vec![3, 0, 4, 0],
                    vec![0],
                ],
                2 => vec![
                    1u16.to_le_bytes().to_vec(),
                    2u16.to_le_bytes().to_vec(),
                    vec![3, 0, 4, 0],
                    vec![9; 10],
                ],
                _ => vec![
                    1u16.to_le_bytes().to_vec(),
                    2u16.to_le_bytes().to_vec(),
                    vec![3, 0, 4, 0],
                    vec![1],
                    vec![7; 10],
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
            let version = if mode == 2 { 0x0a00_0110 } else { 0x0a00_0111 };
            let stream = make_stream(e, version, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            let this = e.mem.alloc(0x50);
            e.mem.set_u32(this, vt);
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a7_6340, tri_strips_data::save_binary(Ptr, Ptr)))
        .with(sd_diff)
        .goes_by_address(&[GEOM_DATA_SAVE])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            object_world(e);
            register_stream_doubles(e);
            e.register(GEOM_DATA_SAVE, |_, _| Ret::default());
            e.register(FAKE_WRITE, |_, a| a[2].into_ret());
            let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            let this = e.mem.alloc(0x50);
            if c.word(0) >= 1 {
                let lengths = e.mem.alloc(4);
                e.mem.set_u16(this + 0x40, 2);
                e.mem.set_u16(this + 0x44, 2);
                e.mem.set_u32(this + 0x48, lengths);
            }
            if c.word(0) == 2 {
                let lists = e.mem.alloc(12);
                e.mem.set_u32(this + 0x4c, lists);
            }
            vec![this, stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a7_6430,
        tri_strips_data::get_viewer_strings(Ptr, Ptr)
    ))
    .with(sd_diff)
    .goes_by_address(&[ARRAY_SET_AT, NI_ALLOC])
    .setup(|e, _| {
        object_world(e);
        all_viewer_doubles(e);
        let this = e.mem.alloc(0x50);
        e.mem.set_u16(this + 0x44, 3);
        e.mem.set_u32(this + 0x48, 0x3000);
        e.mem.set_u32(this + 0x4c, 0x4000);
        let strings = make_viewer_strings(e, 1, 4);
        vec![this, strings]
    })
    .goes_by_address(&[0x0096_ad30])
    .run()
    .assert_same();
}
