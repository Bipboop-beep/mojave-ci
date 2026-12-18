//! Differential tests for the 29 `gamebryo-027` functions in `NiGeometryData`
//! (`00a66970`..`00a688b0`), including `ROUNDING_BY_THREAD` coverage on float comparisons,
//! bound copy and vertex sorting.

use super::math_world::{
    all_viewer_doubles, make_rtti, make_stream, make_viewer_strings, object_world,
    FAKE_STREAM_REG_OBJ, ROUNDING_BY_THREAD,
};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::typed::MAIN_THREAD;
use engine_typed::nimain::{geometry_data, NIMAIN};

const GEOMETRY_GROUP: u32 = 0x011f_4880;
const NEXT_ID: u32 = 0x011a_9b14;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_SIZED_DELETE: u32 = 0x00aa_1460;
const BOUND_COMPUTE: u32 = 0x00a7_ee30;
const GEOM_DATA_DESTRUCT: u32 = 0x00a6_7c70;
const NOTHING_STUB: u32 = 0x00a8_9af0;
const LEAF_ZERO: u32 = 0x00e7_cd40;
const POINTS_DIFFER: u32 = 0x0043_9090;
const COLORS_DIFFER: u32 = 0x004a_4c90;
const UVS_DIFFER: u32 = 0x0051_c330;
const BOUNDS_DIFFER: u32 = 0x00a9_26b0;
const STRINGS_SET_AT: u32 = 0x0096_ae90;
const STREAM_GET_OBJECT: u32 = 0x00a6_3430;
const FAKE_READ: u32 = 0x00ff_2a00;
const FAKE_WRITE: u32 = 0x00ff_2a04;
const FAKE_SAVE_LINK: u32 = 0x00ff_2a08;
const FAKE_SLOT_BASE: u32 = 0x00ff_2a20;

fn make_gd_vtable(e: &mut Engine) -> u32 {
    let vt = e.mem.alloc(0xa0);
    for slot in [0x04u32, 0x08, 0x54, 0x5c, 0x60, 0x8c] {
        let addr = FAKE_SLOT_BASE + slot;
        e.mem.set_u32(vt + slot, addr);
        e.register(addr, |_, _| Ret::default());
    }
    vt
}

fn make_agd(e: &mut Engine, vt: u32, ready: bool, flags: u32, with_stream: bool) -> u32 {
    e.register_double(FAKE_SLOT_BASE + 0x8c, move |_, _| {
        u32::from(ready).into_ret()
    });
    let agd = e.mem.alloc(0x40);
    e.mem.set_u32(agd, vt);
    e.mem.set_u32(agd + 4, 1);
    e.mem.set_u32(agd + 0x2c, flags);
    if with_stream {
        let streams = e.mem.alloc(0x80);
        let blocks = e.mem.alloc(0x20);
        let buf = e.mem.alloc(0x40);
        e.mem.set_u32(blocks + 4, buf);
        e.mem.set_u32(agd + 0x10, 6);
        e.mem.set_u32(agd + 0x14, streams);
        e.mem.set_u32(agd + 0x1c, 1);
        e.mem.set_u32(agd + 0x20, blocks);
        for s in 0..6u32 {
            let entry = streams + s * 0x14;
            e.mem.set_u32(entry, 1);
            e.mem.set_u32(entry + 8, 12);
            e.mem.set_u32(entry + 0x0c, 0);
            e.mem.set_u32(entry + 0x10, 4 * s);
        }
    }
    agd
}

fn build_sortable_gd(e: &mut Engine, n: u16) -> u32 {
    let gd = e.mem.alloc(0x40);
    e.mem.set_u16(gd + 8, n);
    e.mem.set_u16(gd + 0x0c, 1);
    let verts = e.mem.alloc(u32::from(n) * 12);
    let norms = e.mem.alloc(u32::from(n) * 12);
    let cols = e.mem.alloc(u32::from(n) * 16);
    let uvs = e.mem.alloc(u32::from(n) * 8);
    let coords: &[(f32, f32, f32)] = &[
        (3.0, 1.0, 0.0),
        (1.0, 2.0, 0.0),
        (2.0, 0.0, 1.0),
        (1.0, 2.0, 0.0),
        (0.5, 4.0, -1.0),
        (2.0, 0.0, 1.0),
    ];
    for i in 0..usize::from(n) {
        let (x, y, z) = coords[i % coords.len()];
        let v = verts + 12 * i as u32;
        e.mem.set_f32(v, x);
        e.mem.set_f32(v + 4, y);
        e.mem.set_f32(v + 8, z);
        let nm = norms + 12 * i as u32;
        e.mem.set_f32(nm, (i as f32) * 0.5);
        e.mem.set_f32(nm + 4, 1.0);
        e.mem.set_f32(nm + 8, 0.0);
        let cl = cols + 16 * i as u32;
        e.mem.set_f32(cl, 1.0 - (i as f32) * 0.1);
        e.mem.set_f32(cl + 4, 0.5);
        e.mem.set_f32(cl + 8, 0.25);
        e.mem.set_f32(cl + 12, 1.0);
        let uv = uvs + 8 * i as u32;
        e.mem.set_f32(uv, (n as f32) - (i as f32));
        e.mem.set_f32(uv + 4, 0.5);
    }
    e.mem.set_u32(gd + 0x20, verts);
    e.mem.set_u32(gd + 0x24, norms);
    e.mem.set_u32(gd + 0x28, cols);
    e.mem.set_u32(gd + 0x2c, uvs);
    gd
}

#[test]
fn geometry_data_rtti_constructors_destructor_group_and_accessors() {
    Diff::new(entry!(0x00a6_7bf0, geometry_data::get_rtti() -> Ptr))
        .family(&NIMAIN)
        .run()
        .assert_same();

    Diff::new(entry!(0x00a6_7c00, geometry_data::construct(Ptr) -> Ptr))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            let this = e.mem.alloc(0x40);
            e.mem.set_u16(this + 0x0e, 0xffff);
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a6_7b20,
        geometry_data::construct_with_data(Ptr, u32, u32, u32, u32, u32, u32, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[BOUND_COMPUTE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 3]), Input::Flag])
    .setup(|e, c| {
        object_world(e);
        e.map(0x011a_9000, 0x1000);
        e.mem.set_u16(NEXT_ID, 12);
        e.register(BOUND_COMPUTE, |_, _| Ret::default());
        let verts = if c.word(1) != 0 { e.mem.alloc(36) } else { 0 };
        vec![
            e.mem.alloc(0x40),
            c.word(0),
            verts,
            0x2000,
            0x3000,
            0x4000,
            1,
            0x2000,
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_8800,
        geometry_data::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&NIMAIN)
    .goes_by_address(&[GEOM_DATA_DESTRUCT, NI_SIZED_DELETE])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        e.register(GEOM_DATA_DESTRUCT, |_, _| Ret::default());
        e.register(NI_SIZED_DELETE, |_, _| Ret::default());
        vec![e.mem.alloc(0x40), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a6_69c0, geometry_data::get_group(Ptr) -> u32))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            e.mem.set_u32(GEOMETRY_GROUP, 0x4444_5555);
            vec![e.mem.alloc(0x40)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00a6_69d0, geometry_data::set_group(Ptr, Ptr)))
        .family(&NIMAIN)
        .control_words(&[MAIN_THREAD])
        .setup(|e, _| {
            object_world(e);
            vec![e.mem.alloc(0x40), 0x8888_9999]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a6_6c00,
        geometry_data::contains_vertex_data(Ptr, u32) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 3, 4, 5, 6, 13, 14, 15]), Input::Flag])
    .setup(|e, c| {
        let vt = make_gd_vtable(e);
        let from_buf = c.word(1);
        e.register_double(FAKE_SLOT_BASE + 4, move |_, _| from_buf.into_ret());
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x20, 0x1000);
        e.mem.set_u32(this + 0x24, 0x2000);
        e.mem.set_u32(this + 0x28, 0x3000);
        e.mem.set_u32(this + 0x2c, 0x4000);
        e.mem.set_u16(this + 0x0c, 0x1001);
        if from_buf != 0 {
            let buf = e.mem.alloc(8);
            e.mem.set_u32(buf, vt);
            e.mem.set_u32(this + 0x34, buf);
        }
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_6f90,
        geometry_data::get_block_allocation_size(Ptr) -> u32
    ))
    .family(&NIMAIN)
    .goes_by_address(&[LEAF_ZERO])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let this = e.mem.alloc(0x40);
        e.mem.set_u16(this + 8, 5);
        if c.word(0) >= 1 {
            e.mem.set_u32(this + 0x20, 0x1000);
            e.mem.set_u32(this + 0x24, 0x2000);
            e.mem.set_u32(this + 0x28, 0x3000);
            e.mem.set_u32(this + 0x2c, 0x4000);
            e.mem
                .set_u16(this + 0x0c, if c.word(0) == 2 { 0x1001 } else { 0x0001 });
        }
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a6_7020, geometry_data::copy_bound(Ptr, Ptr)))
        .family(&NIMAIN)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[Input::Flag, Input::Of(&[0x40a0_0000, 0x7f80_0001])])
        .setup(|e, c| {
            let this = e.mem.alloc(0x40);
            e.mem.set_f32(this + 0x10, 1.0);
            e.mem.set_f32(this + 0x14, -2.5);
            e.mem.set_f32(this + 0x18, 3.25);
            e.mem.set_u32(this + 0x1c, c.word(1));
            let out = if c.word(0) != 0 { e.mem.alloc(0x10) } else { 0 };
            vec![this, out]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a6_7050,
        geometry_data::set_consistency(Ptr, u32)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let vt = make_gd_vtable(e);
        let this = e.mem.alloc(0x40);
        e.mem.set_u16(this + 0x0e, 0xf123);
        if c.word(0) >= 1 {
            let agd = make_agd(e, vt, c.word(0) == 2, 0, false);
            e.mem.set_u32(this + 0x30, agd);
        }
        vec![this, 0x4000]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_7260,
        geometry_data::set_additional_data(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        object_world(e);
        let vt = make_gd_vtable(e);
        let old = make_agd(e, vt, false, 0, false);
        let new = make_agd(e, vt, false, 0, false);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x30, old);
        let arg = match c.word(0) {
            0 => old,
            1 => 0,
            _ => new,
        };
        vec![this, arg]
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_data_locks_and_locked_streams() {
    Diff::new(entry!(
        0x00a6_7360,
        geometry_data::lock_vertex_buffers(Ptr, u32) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let vt = make_gd_vtable(e);
        let this = e.mem.alloc(0x40);
        match c.word(0) {
            0 => e.mem.set_u8(this + 0x3a, 1),
            1 => (),
            2 => {
                let agd = make_agd(e, vt, false, 0, true);
                e.mem.set_u32(this + 0x30, agd);
            }
            _ => {
                let agd = make_agd(e, vt, true, 0, true);
                e.mem.set_u32(this + 0x30, agd);
            }
        }
        vec![this, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_73d0,
        geometry_data::unlock_vertex_buffers(Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let vt = make_gd_vtable(e);
        let this = e.mem.alloc(0x40);
        if c.word(0) >= 1 {
            e.mem.set_u8(this + 0x3a, 1);
            e.mem.set_u8(this + 0x3b, u8::from(c.word(0) == 2));
            let agd = make_agd(e, vt, c.word(0) >= 2, 0, true);
            e.mem.set_u32(this + 0x30, agd);
        }
        vec![this]
    })
    .run()
    .assert_same();

    fn stream_setup(e: &mut Engine, mode: u32, flags: u32) -> (u32, u32) {
        let vt = make_gd_vtable(e);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x20, 0x1111);
        e.mem.set_u32(this + 0x24, 0x2222);
        e.mem.set_u32(this + 0x28, 0x3333);
        e.mem.set_u32(this + 0x2c, 0x4444);
        if mode >= 1 {
            e.mem.set_u8(this + 0x3a, 1);
        }
        if mode >= 2 {
            let agd = make_agd(e, vt, mode >= 3, flags, mode == 4);
            e.mem.set_u32(this + 0x30, agd);
        }
        let out = e.mem.alloc(0x10);
        (this, out)
    }

    Diff::new(entry!(
        0x00a6_7410,
        geometry_data::get_locked_vertices(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let (this, out) = stream_setup(e, c.word(0), 0);
        vec![this, out]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_74b0,
        geometry_data::get_additional_stream_1(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        let (this, out) = stream_setup(e, c.word(0), c.word(1));
        vec![this, out]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_7530,
        geometry_data::get_additional_stream_2(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        let (this, out) = stream_setup(e, c.word(0), c.word(1));
        vec![this, out]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_75b0,
        geometry_data::get_locked_normals(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        let (this, out) = stream_setup(e, c.word(0), c.word(1));
        vec![this, out]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_7660,
        geometry_data::get_locked_colors(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 2, 3, 0x22, 0x23]),
    ])
    .setup(|e, c| {
        let (this, out) = stream_setup(e, c.word(0), c.word(1));
        vec![this, out]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_7720,
        geometry_data::get_locked_textures(Ptr, u32, Ptr)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let (this, out) = stream_setup(e, c.word(0), c.word(1));
        vec![this, 0, out]
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_data_sort_equality_streaming_and_viewer_strings() {
    Diff::new(entry!(
        0x00a6_6970,
        geometry_data::float_order_arrays(Ptr, Ptr, u32) -> i32
    ))
    .family(&NIMAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let a = e.mem.alloc(16);
        let b = e.mem.alloc(16);
        let (va, vb, cnt): (&[u32], &[u32], u32) = match c.word(0) {
            0 => (&[], &[], 0),
            1 => (&[0x3f80_0000, 0x4000_0000], &[0x3f80_0000, 0x4040_0000], 2),
            2 => (&[0x3f80_0000, 0x4040_0000], &[0x3f80_0000, 0x4000_0000], 2),
            3 => (&[0x7fc0_0001, 0x3f80_0000], &[0x3f80_0000, 0x3f80_0000], 2),
            _ => (&[0x8000_0000, 0x3f80_0000], &[0x0000_0000, 0x3f80_0000], 2),
        };
        for (i, &w) in va.iter().enumerate() {
            e.mem.set_u32(a + 4 * i as u32, w);
        }
        for (i, &w) in vb.iter().enumerate() {
            e.mem.set_u32(b + 4 * i as u32, w);
        }
        vec![a, b, cnt]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_6db0,
        geometry_data::compare_vertices(Ptr, u32, u32, u32) -> i32
    ))
    .family(&NIMAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[1, 3, 4]),
        Input::Of(&[0x0f, 0x0e, 0x0c, 0x08]),
    ])
    .setup(|e, c| {
        let gd = build_sortable_gd(e, 6);
        vec![gd, c.word(0), c.word(1), c.word(2)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_72b0,
        geometry_data::median_of_three(Ptr, Ptr, u32, i32, i32) -> u32
    ))
    .family(&NIMAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        let gd = build_sortable_gd(e, 6);
        let idx = e.mem.alloc(12);
        let perms: &[[u16; 3]] = &[
            [4, 1, 0],
            [4, 0, 1],
            [1, 0, 4],
            [0, 1, 4],
            [0, 4, 1],
            [1, 4, 0],
        ];
        let p = perms[c.word(0) as usize];
        for (i, &v) in p.iter().enumerate() {
            e.mem.set_u16(idx + 2 * i as u32, v);
        }
        vec![gd, idx, 0x0f, 0, 2]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_7dd0,
        geometry_data::quicksort_indices(Ptr, Ptr, u32, i32, i32)
    ))
    .family(&NIMAIN)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 5])])
    .setup(|e, c| {
        let gd = build_sortable_gd(e, 6);
        let idx = e.mem.alloc(16);
        for (i, &v) in [0u16, 1, 2, 3, 4, 5].iter().enumerate() {
            e.mem.set_u16(idx + 2 * i as u32, v);
        }
        vec![gd, idx, 0x0f, 0, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_8820,
        geometry_data::sort_vertices(Ptr, Ptr, Ptr, u32)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[NI_ALLOC])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 6])])
    .setup(|e, c| {
        e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
        let gd = build_sortable_gd(e, c.word(0) as u16);
        let order = e.mem.alloc(4);
        let inv = e.mem.alloc(4);
        vec![gd, order, inv, 0x0f]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_6f50,
        geometry_data::register_streamables(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        object_world(e);
        let mode = c.word(0);
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        e.register_double(FAKE_STREAM_REG_OBJ, move |_, _| {
            u32::from(mode != 0).into_ret()
        });
        let vt = make_gd_vtable(e);
        e.register_double(FAKE_SLOT_BASE + 0x54, move |_, _| {
            u32::from(mode == 3).into_ret()
        });
        let this = e.mem.alloc(0x40);
        if mode >= 2 {
            let agd = make_agd(e, vt, false, 0, false);
            e.mem.set_u32(this + 0x30, agd);
        }
        vec![this, stream]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00a6_77e0, geometry_data::link_object(Ptr, Ptr)))
        .family(&NIMAIN)
        .goes_by_address(&[NOTHING_STUB])
        .control_words(&[MAIN_THREAD])
        .inputs(&[Input::Of(&[0x0a03_0006, 0x0a03_0007])])
        .setup(|e, c| {
            object_world(e);
            let vt = make_gd_vtable(e);
            let linked = make_agd(e, vt, false, 0, false);
            e.register_double(STREAM_GET_OBJECT, move |_, _| linked.into_ret());
            let stream = make_stream(e, c.word(0), FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
            vec![e.mem.alloc(0x40), stream]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00a6_7aa0,
        geometry_data::read_texture_coords(Ptr, Ptr, u32)
    ))
    .family(&NIMAIN)
    .control_words(&[MAIN_THREAD])
    .setup(|e, _| {
        e.register(FAKE_READ, |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[1] + i, (i & 0xff) as u8);
            }
            a[2].into_ret()
        });
        let stream = make_stream(e, 0x1402_0007, FAKE_READ, FAKE_WRITE, FAKE_SAVE_LINK);
        let buf = e.mem.alloc(32);
        vec![stream, buf, 4]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_7840,
        geometry_data::is_equal(Ptr, Ptr) -> bool
    ))
    .family(&NIMAIN)
    .goes_by_address(&[POINTS_DIFFER, COLORS_DIFFER, UVS_DIFFER, BOUNDS_DIFFER])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10])])
    .setup(|e, c| {
        object_world(e);
        let mode = c.word(0);
        let rtti = make_rtti(e, b"NiGeometryData", 0);
        let vt = make_gd_vtable(e);
        e.register_double(FAKE_SLOT_BASE + 8, move |_, _| rtti.into_ret());
        e.register_double(FAKE_SLOT_BASE + 0x5c, move |_, _| {
            u32::from(mode != 9).into_ret()
        });
        e.register_double(POINTS_DIFFER, move |e, a| {
            u32::from(e.mem.u32(a[0]) != e.mem.u32(a[1])).into_ret()
        });
        e.register_double(COLORS_DIFFER, move |e, a| {
            u32::from(e.mem.u32(a[0]) != e.mem.u32(a[1])).into_ret()
        });
        e.register_double(UVS_DIFFER, move |e, a| {
            u32::from(e.mem.u32(a[0]) != e.mem.u32(a[1])).into_ret()
        });
        e.register_double(BOUNDS_DIFFER, move |_, _| u32::from(mode == 5).into_ret());
        let a = build_sortable_gd(e, 2);
        let b = build_sortable_gd(e, 2);
        e.mem.set_u32(a, vt);
        e.mem.set_u32(b, vt);
        let agd_a = make_agd(e, vt, false, 0, false);
        let agd_b = make_agd(e, vt, false, 0, false);
        e.mem.set_u32(a + 0x30, agd_a);
        e.mem.set_u32(b + 0x30, agd_b);
        match mode {
            0 => e.mem.set_u16(b + 8, 1),
            1 => e.mem.set_u8(b + 0x38, 1),
            2 => e.mem.set_f32(e.mem.u32(b + 0x20), 99.0),
            3 => e.mem.set_u16(b + 0x0c, 0x1001),
            4 => e.mem.set_f32(e.mem.u32(b + 0x24), 99.0),
            5 => (),
            6 => e.mem.set_f32(e.mem.u32(b + 0x28), 99.0),
            7 => e.mem.set_f32(e.mem.u32(b + 0x2c), 99.0),
            8 => e.mem.set_u32(b + 0x30, 0),
            _ => (),
        }
        vec![a, b]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00a6_88b0,
        geometry_data::get_viewer_strings(Ptr, Ptr)
    ))
    .family(&NIMAIN)
    .goes_by_address(&[STRINGS_SET_AT, 0x00aa_1070])
    .control_words(&[MAIN_THREAD])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        object_world(e);
        all_viewer_doubles(e);
        let vt = make_gd_vtable(e);
        let this = build_sortable_gd(e, 2);
        if c.word(0) != 0 {
            let agd = make_agd(e, vt, false, 0, false);
            e.mem.set_u32(this + 0x30, agd);
        }
        let strings = make_viewer_strings(e, 20, 4);
        vec![this, strings]
    })
    .run()
    .assert_same();
}
