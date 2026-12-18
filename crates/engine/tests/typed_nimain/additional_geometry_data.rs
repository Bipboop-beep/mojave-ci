//! Differential tests for `NiAdditionalGeometryData`, `NiAGDDataStream` and `NiAGDDataBlock`
//! (all 26 functions, `00a72510`..`00a73e40`).

use super::math_world::{
    all_viewer_doubles, make_rtti, make_stream, make_viewer_strings, object_world,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::crt::CRT;
use engine_typed::nimain::{additional_geometry_data, NIMAIN};
use engine_typed::scene::SCENE;

const MEMORY_MANAGER_ALLOC: u32 = 0x00aa_3e40;
const MEMORY_MANAGER_FREE: u32 = 0x00aa_4060;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_NEW: u32 = 0x00aa_13e0;
const CONSTRUCT_ARRAY: u32 = 0x0040_1050;
const BLOCK_ARRAY_SET_SIZE: u32 = 0x00a9_0180;
const BLOCK_IS_EQUAL: u32 = 0x00a7_2440;
const STREAM_ELEMENT_SIZES: u32 = 0x00a7_2330;
const STRINGS_SET_AT: u32 = 0x0096_ae90;

const FAKE_BLOCK_DELETE: u32 = 0x00ff_2360;
const FAKE_BLOCK_ALLOC: u32 = 0x00ff_2364;
const FAKE_BLOCK_PROTECT: u32 = 0x00ff_2368;
const FAKE_BLOCK_END_CHANGE: u32 = 0x00ff_236c;
const FAKE_BLOCK_FREE: u32 = 0x00ff_2370;
const FAKE_CREATE_BLOCK: u32 = 0x00ff_2374;
const FAKE_RTTI_A: u32 = 0x00ff_2378;
const FAKE_RTTI_B: u32 = 0x00ff_237c;
const FAKE_READ: u32 = 0x00ff_2380;
const FAKE_WRITE: u32 = 0x00ff_2384;
const FAKE_SAVE_LINK: u32 = 0x00ff_2388;

fn register_mem_doubles(e: &mut Engine, alloc_ok: bool) {
    e.register_double(MEMORY_MANAGER_ALLOC, move |e, a| {
        if alloc_ok {
            e.mem.alloc(a[1].clamp(1, 0x400))
        } else {
            0
        }
        .into_ret()
    });
    e.register(MEMORY_MANAGER_FREE, |_, _| Ret::default());
    e.register(NI_FREE, |_, _| Ret::default());
    e.register_double(NI_NEW, move |e, a| {
        if alloc_ok { e.mem.alloc(a[0]) } else { 0 }.into_ret()
    });
    e.register(CONSTRUCT_ARRAY, |_, _| Ret::default());
}

fn make_block_vtable(e: &mut Engine) -> u32 {
    e.register(FAKE_BLOCK_DELETE, |_, _| Ret::default());
    e.register(FAKE_BLOCK_ALLOC, |e, a| e.mem.alloc(a[1].max(1)).into_ret());
    e.register(FAKE_BLOCK_PROTECT, |_, _| Ret::default());
    e.register(FAKE_BLOCK_END_CHANGE, |_, _| Ret::default());
    e.register(FAKE_BLOCK_FREE, |_, _| Ret::default());
    let vt = e.mem.alloc(0x20);
    e.mem.set_u32(vt, FAKE_BLOCK_DELETE);
    e.mem.set_u32(vt + 4, FAKE_BLOCK_ALLOC);
    e.mem.set_u32(vt + 8, FAKE_BLOCK_PROTECT);
    e.mem.set_u32(vt + 0x0c, FAKE_BLOCK_END_CHANGE);
    e.mem.set_u32(vt + 0x10, FAKE_BLOCK_FREE);
    vt
}

fn make_block(e: &mut Engine, vt: u32, size: u32, data: u32, own: u8) -> u32 {
    let b = e.mem.alloc(0x10);
    e.mem.set_u32(b, vt);
    e.mem.set_u32(b + 4, size);
    e.mem.set_u32(b + 8, data);
    e.mem.set_u8(b + 0x0c, own);
    b
}

fn attach_blocks(e: &mut Engine, agd: u32, blocks: &[u32]) {
    let cap = blocks.len().max(2) as u32;
    let base = e.mem.alloc(cap * 4);
    let mut non_null = 0u16;
    for (i, &b) in blocks.iter().enumerate() {
        e.mem.set_u32(base + 4 * i as u32, b);
        if b != 0 {
            non_null += 1;
        }
    }
    e.mem.set_u32(agd + 0x20, base);
    e.mem.set_u16(agd + 0x24, cap as u16);
    e.mem.set_u16(agd + 0x26, blocks.len() as u16);
    e.mem.set_u16(agd + 0x28, non_null);
    e.mem.set_u16(agd + 0x2a, 2);
}

fn write_stream_entry(
    e: &mut Engine,
    entry: u32,
    flags: u8,
    kind: u32,
    unit: u32,
    total: u32,
    stride: u32,
    block_idx: u32,
    block_off: u32,
) {
    e.mem.set_u8(entry, flags);
    e.mem.set_u32(entry + 0x04, kind);
    e.mem.set_u32(entry + 0x08, unit);
    e.mem.set_u32(entry + 0x0c, total);
    e.mem.set_u32(entry + 0x10, stride);
    e.mem.set_u32(entry + 0x14, block_idx);
    e.mem.set_u32(entry + 0x18, block_off);
}

#[test]
fn agd_block_helpers_and_accessors() {
    Diff::new(entry!(
        0x00a7_2510,
        additional_geometry_data::block_allocate_buffer(Ptr, u32) -> u32
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 64])])
    .setup(|e, c| {
        register_mem_doubles(e, true);
        vec![e.mem.alloc(0x10), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_2530,
        additional_geometry_data::block_free_buffer(Ptr, u32)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        register_mem_doubles(e, true);
        let b = e.mem.alloc(0x10);
        e.mem.set_u32(b + 8, 0x8888);
        e.mem.set_u8(b + 0x0c, u8::from(c.word(0) == 1));
        vec![b, if c.word(0) == 2 { 0x9999 } else { 0 }]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_2550,
        additional_geometry_data::get_data_block(Ptr, u32, Ptr) -> u32
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let vt = make_block_vtable(e);
        let b1 = make_block(e, vt, 48, 0x6000, 1);
        let agd = e.mem.alloc(0x2c);
        attach_blocks(e, agd, &[0, b1]);
        let size_out = e.mem.alloc(4);
        e.mem.set_u32(size_out, 0xdead);
        vec![agd, c.word(0), size_out]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_2590,
        additional_geometry_data::get_data_block_writable(Ptr, u32, Ptr) -> u32
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let vt = make_block_vtable(e);
        let b1 = make_block(e, vt, 64, 0x7000, 1);
        let agd = e.mem.alloc(0x2c);
        attach_blocks(e, agd, &[0, b1]);
        let size_out = e.mem.alloc(4);
        vec![agd, c.word(0), size_out]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_25d0,
        additional_geometry_data::end_data_block_change(Ptr, u32)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let vt = make_block_vtable(e);
        let b1 = make_block(e, vt, 64, 0x7000, 1);
        let agd = e.mem.alloc(0x2c);
        e.mem.set_u32(agd + 8, 5);
        attach_blocks(e, agd, &[0, b1]);
        vec![agd, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_27b0,
        additional_geometry_data::get_data_block_count(Ptr) -> u16
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        let agd = e.mem.alloc(0x2c);
        e.mem.set_u16(agd + 0x26, 7);
        vec![agd]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_27c0,
        additional_geometry_data::create_agd_data_block() -> Ptr
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        register_mem_doubles(e, c.word(0) != 0);
        vec![]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_2ca0,
        additional_geometry_data::set_data_block_count(Ptr, u32)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        e.register(BLOCK_ARRAY_SET_SIZE, |_, _| Ret::default());
        vec![e.mem.alloc(0x2c), 4]
    })
    .run()
    .assert_same();
}

#[test]
fn agd_stream_block_mutation_and_lifecycle() {
    Diff::new(entry!(
        0x00a7_2600,
        additional_geometry_data::remove_data_block(Ptr, u32, u8) -> bool
    ))
    .family(&NIMAIN)
    .family(&SCENE)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        let vt = make_block_vtable(e);
        let b1 = make_block(e, vt, 32, 0x5000, 1);
        let agd = e.mem.alloc(0x2c);
        attach_blocks(e, agd, &[0, b1]);
        let entries = e.mem.alloc(0x1c * 2);
        write_stream_entry(e, entries, 1, 3, 12, 48, 12, 1, 4);
        write_stream_entry(e, entries + 0x1c, 2, 4, 16, 64, 16, 0, 8);
        e.mem.set_u32(agd + 0x10, 2);
        e.mem.set_u32(agd + 0x14, entries);
        vec![agd, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_26a0,
        additional_geometry_data::set_data_stream(Ptr, u32, u32, u32, u32, u16, u32, u32) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let agd = e.mem.alloc(0x2c);
        e.mem.set_u16(agd + 0x0c, 10);
        e.mem.set_u32(agd + 0x10, 2);
        if c.word(0) != 2 {
            let entries = e.mem.alloc(0x1c * 2);
            e.mem.set_u32(agd + 0x14, entries);
        }
        e.mem.set_u16(agd + 0x26, 2);
        let (stream, bidx, vcount) = match c.word(0) {
            0 => (0, 1, 9),
            1 => (2, 1, 10),
            2 => (0, 1, 10),
            3 => (0, 3, 10),
            _ => (1, 1, 10),
        };
        vec![agd, stream, bidx, 16, 3, vcount, 12, 24]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_2720,
        additional_geometry_data::get_data_stream(Ptr, u32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        let vt = make_block_vtable(e);
        let b0 = make_block(e, vt, 32, 0x9000, 1);
        let agd = e.mem.alloc(0x2c);
        e.mem.set_u16(agd + 0x0c, 8);
        e.mem.set_u32(agd + 0x10, 1);
        attach_blocks(e, agd, &[b0, 0]);
        let entries = e.mem.alloc(0x1c);
        let stream = if c.word(0) == 0 { 1 } else { 0 };
        if c.word(0) != 1 {
            e.mem.set_u32(agd + 0x14, entries);
        }
        let (kind, bidx, boff) = match c.word(0) {
            2 => (0, 0, 0),
            3 => (3, 5, 0),
            4 => (3, 1, 0),
            5 => (3, 0, 64),
            _ => (3, 0, 8),
        };
        write_stream_entry(e, entries, 1, kind, 12, 96, 12, bidx, boff);
        let out = e.mem.alloc(24);
        vec![
            agd,
            stream,
            out,
            out + 4,
            out + 8,
            out + 12,
            out + 16,
            out + 20,
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_2bb0,
        additional_geometry_data::set_data_block(Ptr, u32, u32, u32, u8) -> bool
    ))
    .family(&NIMAIN)
    .family(&CRT)
    .family(&SCENE)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        let mode = c.word(0);
        let bvt = make_block_vtable(e);
        let new_blk = make_block(e, bvt, 0, 0, 0);
        e.register_double(FAKE_CREATE_BLOCK, move |_, _| {
            if mode == 0 { 0 } else { new_blk }.into_ret()
        });
        e.register(BLOCK_ARRAY_SET_SIZE, |e, a| {
            let new_base = e.mem.alloc(a[1] * 4);
            e.mem.set_u32(a[0] + 4, new_base);
            e.mem.set_u16(a[0] + 8, a[1] as u16);
            Ret::default()
        });
        let avt = e.mem.alloc(0xa0);
        e.mem.set_u32(avt + 0x90, FAKE_CREATE_BLOCK);
        let agd = e.mem.alloc(0x2c);
        e.mem.set_u32(agd, avt);
        e.mem.set_u16(agd + 0x0c, if mode == 2 { 10 } else { 100 });
        let existing = make_block(e, bvt, 16, 0x7000, 1);
        attach_blocks(e, agd, &[existing]);
        let src = e.mem.alloc(32);
        for i in 0..32u32 {
            e.mem.set_u8(src + i, i as u8);
        }
        let (idx, data, size, copy) = match mode {
            0 => (1, src, 16, 1),
            1 => (1, src, 16, 0),
            2 => (3, src, 16, 1),
            3 => (1, 0, 16, 1),
            4 => (0, src, 16, 1),
            _ => (0, src, 32, 1),
        };
        vec![agd, idx, data, size, copy]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_34c0,
        additional_geometry_data::construct(Ptr) -> Ptr
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        object_world(e);
        vec![e.mem.alloc(0x2c)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_3e20,
        additional_geometry_data::create_object() -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_NEW])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        object_world(e);
        register_mem_doubles(e, c.word(0) != 0);
        vec![]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a7_3080, additional_geometry_data::destruct(Ptr)))
        .family(&NIMAIN)
        .family(&SCENE)
        .goes_by_address(&[NI_FREE])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0, 1])])
        .setup(|e, c| {
            object_world(e);
            register_mem_doubles(e, true);
            let vt = make_block_vtable(e);
            let agd = e.mem.alloc(0x2c);
            if c.word(0) != 0 {
                let b0 = make_block(e, vt, 16, 0x5000, 1);
                attach_blocks(e, agd, &[b0, 0]);
                let streams = e.mem.alloc(0x1c);
                e.mem.set_u32(agd + 0x10, 1);
                e.mem.set_u32(agd + 0x14, streams);
            }
            vec![agd]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a7_30e0,
        additional_geometry_data::set_data_stream_count(Ptr, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[CONSTRUCT_ARRAY, 0x00ec_44d0])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        register_mem_doubles(e, c.word(0) != 2);
        let agd = e.mem.alloc(0x2c);
        if c.word(0) == 1 {
            let old = e.mem.alloc(0x1c);
            write_stream_entry(e, old, 3, 2, 8, 32, 8, 0, 0);
            e.mem.set_u32(agd + 0x10, 1);
            e.mem.set_u32(agd + 0x14, old);
        }
        let count = if c.word(0) == 2 { 0x1000_0000 } else { 2 };
        vec![agd, count]
    })
    .run()
    .assert_same();
}

#[test]
fn agd_equality_streaming_and_viewer_strings() {
    Diff::new(entry!(
        0x00a7_27f0,
        additional_geometry_data::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .setup(|e, c| {
        object_world(e);
        let mode = c.word(0);
        let rtti_a = make_rtti(e, b"NiAdditionalGeometryData", 0);
        let rtti_b = make_rtti(e, b"Other", 0);
        e.register_double(FAKE_RTTI_A, move |_, _| rtti_a.into_ret());
        e.register_double(FAKE_RTTI_B, move |_, _| rtti_b.into_ret());
        e.register_double(BLOCK_IS_EQUAL, move |_, _| u32::from(mode != 7).into_ret());
        let vt_a = e.mem.alloc(0x20);
        let vt_b = e.mem.alloc(0x20);
        e.mem.set_u32(vt_a + 8, FAKE_RTTI_A);
        e.mem.set_u32(vt_b + 8, FAKE_RTTI_B);
        let a = e.mem.alloc(0x2c);
        let b = e.mem.alloc(0x2c);
        e.mem.set_u32(a, vt_a);
        e.mem.set_u32(b, if mode == 0 { vt_b } else { vt_a });
        e.mem.set_u16(a + 0x0c, 4);
        e.mem.set_u16(b + 0x0c, if mode == 1 { 5 } else { 4 });
        e.mem.set_u32(a + 0x10, 1);
        e.mem.set_u32(b + 0x10, if mode == 2 { 2 } else { 1 });
        let sa = e.mem.alloc(0x1c);
        let sb = e.mem.alloc(0x1c);
        write_stream_entry(e, sa, 1, 3, 12, 48, 12, 0, 0);
        write_stream_entry(
            e,
            sb,
            if mode == 4 { 2 } else { 1 },
            if mode == 3 { 4 } else { 3 },
            12,
            48,
            12,
            0,
            0,
        );
        e.mem.set_u32(a + 0x14, sa);
        e.mem.set_u32(b + 0x14, sb);
        match mode {
            5 => {
                attach_blocks(e, a, &[0x5000]);
                attach_blocks(e, b, &[0]);
            }
            6 => {
                attach_blocks(e, a, &[0]);
                attach_blocks(e, b, &[0x6000]);
            }
            7 | 8 => {
                attach_blocks(e, a, &[0, 0x5000]);
                attach_blocks(e, b, &[0, 0x6000]);
            }
            _ => {
                attach_blocks(e, a, &[0]);
                attach_blocks(e, b, &[0]);
            }
        }
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_2cb0,
        additional_geometry_data::stream_load_binary(Ptr, u32)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        e.register(FAKE_READ, |e, a| {
            if a[2] == 4 {
                e.mem.set_u32(a[1], 0x1122_3344);
            } else {
                e.mem.set_u8(a[1], 5);
            }
            a[2].into_ret()
        });
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![e.mem.alloc(0x1c), stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_2db0,
        additional_geometry_data::stream_save_binary(Ptr, u32)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        e.register(FAKE_WRITE, |_, a| a[2].into_ret());
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        let entry = e.mem.alloc(0x1c);
        write_stream_entry(e, entry, 3, 2, 8, 32, 8, 0, 4);
        vec![entry, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_2eb0,
        additional_geometry_data::block_load_binary(Ptr, u32, u32, u32, u32, u16)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let mode = c.word(0);
        let bvt = make_block_vtable(e);
        let block = make_block(e, bvt, 0, 0, 0);
        let step = std::rc::Rc::new(std::cell::Cell::new(0u32));
        let st = step.clone();
        e.register_double(FAKE_READ, move |e, a| {
            let n = st.get();
            st.set(n + 1);
            match (mode, n) {
                (_, 0) => e.mem.set_u32(a[1], 64),
                (0, 1) => e.mem.set_u32(a[1], 0),
                (1, 1) => e.mem.set_u32(a[1], 1),
                (1, 2) => e.mem.set_u32(a[1], 0),
                (1, 3) => e.mem.set_u32(a[1], 3),
                (1, 4) => {
                    e.mem.set_u32(a[1], 4);
                    e.mem.set_u32(a[1] + 4, 2);
                    e.mem.set_u32(a[1] + 8, 2);
                }
                (2, 1) => e.mem.set_u32(a[1], 2),
                (2, 2) => {
                    e.mem.set_u32(a[1], 0);
                    e.mem.set_u32(a[1] + 4, 16);
                }
                (2, 3) => e.mem.set_u32(a[1], 2),
                (2, 4) => {
                    e.mem.set_u32(a[1], 4);
                    e.mem.set_u32(a[1] + 4, 4);
                }
                (2, 6) => e.mem.set_u32(a[1], 1),
                (2, 7) => e.mem.set_u32(a[1], 4),
                _ => {}
            }
            a[2].into_ret()
        });
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        let verts = if mode == 1 { 2 } else { 100 };
        vec![block, stream, 0, 0, 0, verts]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_28d0,
        additional_geometry_data::block_save_binary(Ptr, u32, u32, u32, u32, u16)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        e.register(FAKE_WRITE, |_, a| a[2].into_ret());
        e.register(STREAM_ELEMENT_SIZES, |e, a| {
            let cnt = e.mem.u32(a[2]);
            e.mem.set_u32(a[1] + 4 * cnt, 4);
            e.mem.set_u32(a[2], cnt + 1);
            Ret::default()
        });
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        let bvt = make_block_vtable(e);
        let data = e.mem.alloc(128);
        let block = make_block(e, bvt, 128, data, 1);
        let entries = e.mem.alloc(0x1c * 4);
        // Unsorted offsets with a gap to split into 2 parts, plus an entry belonging to another block.
        write_stream_entry(e, entries, 1, 3, 4, 16, 8, 0, 48);
        write_stream_entry(e, entries + 0x1c, 1, 3, 4, 16, 8, 1, 0);
        write_stream_entry(e, entries + 0x38, 1, 3, 4, 16, 8, 0, 4);
        write_stream_entry(e, entries + 0x54, 1, 3, 4, 16, 8, 0, 0);
        let count = if c.word(0) == 0 { 1 } else { 4 };
        vec![block, stream, 0, entries, count, 2]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_3160,
        additional_geometry_data::load_binary(Ptr, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[CONSTRUCT_ARRAY])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        object_world(e);
        register_mem_doubles(e, true);
        let bvt = make_block_vtable(e);
        let blk = make_block(e, bvt, 0, 0, 0);
        e.register_double(FAKE_CREATE_BLOCK, move |_, _| blk.into_ret());
        e.register(BLOCK_ARRAY_SET_SIZE, |e, a| {
            let base = e.mem.alloc(a[1].max(1) * 4);
            e.mem.set_u32(a[0] + 4, base);
            e.mem.set_u16(a[0] + 8, a[1] as u16);
            Ret::default()
        });
        let mode = c.word(0);
        let step = std::rc::Rc::new(std::cell::Cell::new(0u32));
        let st = step.clone();
        e.register_double(FAKE_READ, move |e, a| {
            let n = st.get();
            st.set(n + 1);
            if mode == 0 {
                if a[2] == 2 {
                    e.mem.set_u16(a[1], 0);
                } else if a[2] == 4 {
                    e.mem.set_u32(a[1], 0);
                }
            } else {
                match n {
                    0 => e.mem.set_u16(a[1], 2),
                    1 => e.mem.set_u32(a[1], 1),
                    9 => e.mem.set_u32(a[1], 2),
                    10 => e.mem.set_u8(a[1], 1),
                    11 => e.mem.set_u32(a[1], 16),
                    12 => e.mem.set_u32(a[1], 0),
                    14 => e.mem.set_u8(a[1], 0),
                    _ => {}
                }
            }
            a[2].into_ret()
        });
        let avt = e.mem.alloc(0xa0);
        e.mem.set_u32(avt + 0x90, FAKE_CREATE_BLOCK);
        let agd = e.mem.alloc(0x2c);
        e.mem.set_u32(agd, avt);
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        vec![agd, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_3370,
        additional_geometry_data::save_binary(Ptr, u32)
    ))
    .family(&NIMAIN)
    .family(&SCENE)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        e.register(FAKE_WRITE, |_, a| a[2].into_ret());
        e.register(STREAM_ELEMENT_SIZES, |e, a| {
            let cnt = e.mem.u32(a[2]);
            e.mem.set_u32(a[1] + 4 * cnt, 4);
            e.mem.set_u32(a[2], cnt + 1);
            Ret::default()
        });
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        let agd = e.mem.alloc(0x2c);
        if c.word(0) != 0 {
            let bvt = make_block_vtable(e);
            let data = e.mem.alloc(32);
            let b0 = make_block(e, bvt, 32, data, 1);
            attach_blocks(e, agd, &[b0, 0]);
            let entries = e.mem.alloc(0x1c);
            write_stream_entry(e, entries, 1, 3, 4, 8, 4, 0, 0);
            e.mem.set_u16(agd + 0x0c, 2);
            e.mem.set_u32(agd + 0x10, 1);
            e.mem.set_u32(agd + 0x14, entries);
        }
        vec![agd, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_3530,
        additional_geometry_data::stream_get_viewer_strings(Ptr, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[STRINGS_SET_AT, 0x0096_a610, 0x00aa_1070])
    .control_words(&[MAIN_THREAD])
    .inputs(&[
        Input::Of(&[
            0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0a, 0x0b, 0x0c, 0x0d,
            0x0e, 0x0f, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16, 0x17, 0x18, 0x19, 0x1a, 0x1b,
            0x1c, 0x1d, 0x1e, 0x1f, 0x20, 0x21, 0x22,
        ]),
        Input::Of(&[0, 3]),
    ])
    .setup(|e, c| {
        all_viewer_doubles(e);
        let entry = e.mem.alloc(0x1c);
        write_stream_entry(e, entry, c.word(1) as u8, c.word(0), 4, 16, 4, 0, 0);
        let strings = make_viewer_strings(e, 2, 4);
        vec![entry, strings]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_3d90,
        additional_geometry_data::block_get_viewer_strings(Ptr, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[STRINGS_SET_AT, 0x00aa_1070])
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        all_viewer_doubles(e);
        let bvt = make_block_vtable(e);
        let block = make_block(e, bvt, 128, 0x8000, 1);
        let strings = make_viewer_strings(e, 2, 2);
        vec![block, strings]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a7_3e40,
        additional_geometry_data::get_viewer_strings(Ptr, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[STRINGS_SET_AT, 0x0096_a610, 0x00aa_1070])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        object_world(e);
        all_viewer_doubles(e);
        let agd = e.mem.alloc(0x2c);
        if c.word(0) != 0 {
            let bvt = make_block_vtable(e);
            let b0 = make_block(e, bvt, 64, 0x8000, 1);
            attach_blocks(e, agd, &[b0, 0]);
            let entries = e.mem.alloc(0x1c);
            write_stream_entry(e, entries, 3, 4, 16, 32, 16, 0, 0);
            e.mem.set_u16(agd + 0x0c, 2);
            e.mem.set_u32(agd + 0x10, 1);
            e.mem.set_u32(agd + 0x14, entries);
        }
        let strings = make_viewer_strings(e, 2, 4);
        vec![agd, strings]
    })
    .run()
    .assert_same();
}
