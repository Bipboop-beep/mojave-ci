//! Differential tests for `d3d_stage_state_pool` (24 functions of `gamebryo-064`).

use super::d3d_shaders_core::{setup_base, OBJ_SLOT_BASE, OBJ_VT};
use super::ROUNDING_BY_THREAD;
use crate::configure::Configure;
use engine_core::entry;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::{d3d_stage_state_pool, SHADER};

const MEM_ALLOC: u32 = 0x00aa_3e40;
const MEM_FREE: u32 = 0x00aa_4060;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_ARRAY_ALLOC: u32 = 0x00aa_1420;
const NI_DELETE: u32 = 0x00aa_1460;
const NI_ARRAY_FREE: u32 = 0x00aa_1490;
const CONSTRUCT_ARRAY: u32 = 0x0040_1050;
const SET_REALLOC: u32 = 0x00a3_11e0;
const ADD_UNIQUE: u32 = 0x00e7_ec00;
const MEMCPY: u32 = 0x00ec_44d0;
const MEMSET: u32 = 0x00ec_61c0;
const REMAKE_CHIP: u32 = 0x00e8_bfa0;
const LOCK_VERTICES: u32 = 0x00e8_bff0;
const GET_TEXTURE_SET: u32 = 0x00a6_6960;
const VSNPRINTF: u32 = 0x00ec_6bb5;
const MAP_GET_NEXT: u32 = 0x00b5_7f20;
const MAP_REMOVE_ALL: u32 = 0x00b6_01a0;
const SHADER_MAP_AT: u32 = 0x00a4_63e0;
const STAGE_COORD_INDEX: u32 = 0x00e7_ddf0;
const NI_SHADER_CONSTRUCT: u32 = 0x00a8_f440;
const ENTRY_CONSTRUCT: u32 = 0x00ee_89f0;
const ENTRY_ASSIGN: u32 = 0x00ee_8a10;
const INIT_CS: u32 = 0x00fd_f054;
const DELETE_CS: u32 = 0x00fd_f058;
const LEAVE_CS: u32 = 0x00fd_f100;

fn setup_stage_world(e: &mut Engine) {
    setup_base(e);
    e.map(0x0101_e000, 0x1000);
    e.map(0x0107_1000, 0x1000);
    e.set_global(0x0101_e568, 255.0f64);
    e.set_global(0x0107_18c0, 1e-5f32);
    e.mem.set_u32(0x011b_f558, 4);
    for addr in [
        MEM_FREE,
        NI_FREE,
        NI_DELETE,
        NI_ARRAY_FREE,
        CONSTRUCT_ARRAY,
        ADD_UNIQUE,
        MEMCPY,
        VSNPRINTF,
        MAP_REMOVE_ALL,
        ENTRY_CONSTRUCT,
        ENTRY_ASSIGN,
        INIT_CS,
        DELETE_CS,
        LEAVE_CS,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(NI_SHADER_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(MEM_ALLOC, |e, a| e.mem.alloc(a[1].max(4)).into_ret());
    e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    e.register(NI_ARRAY_ALLOC, |e, a| {
        if a[0] == u32::MAX {
            0u32.into_ret()
        } else {
            e.mem.alloc(a[0].max(4)).into_ret()
        }
    });
    e.register(MEMSET, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1].to_le_bytes()[0]);
        }
        a[0].into_ret()
    });
    e.register(SET_REALLOC, |e, a| {
        let array = e.mem.alloc(4 * a[1].max(1));
        let old = e.mem.u32(a[0]);
        let used = e.mem.u32(a[0] + 8);
        if old != 0 && used != 0 {
            let bytes = e.mem.bytes(old, 4 * used);
            e.mem.write(array, &bytes);
        }
        e.mem.set_u32(a[0], array);
        e.mem.set_u32(a[0] + 4, a[1]);
        Ret::default()
    });
}

#[test]
fn stage_state_group_and_pool_all_thirteen() {
    Diff::new(entry!(
        0x00e8_8fc0,
        d3d_stage_state_pool::stage_state_set_render_state(Ptr, u32, u32, u8)
    ))
    .family(&SHADER)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 2]),
    ])
    .setup(|e, c| {
        setup_stage_world(e);
        e.mem.set_u16(0x0126_f958 + 2, 2);
        e.mem.set_u16(0x0126_f958 + 2 * 2, 8);
        let this = e.mem.alloc(0xb8);
        e.mem.set_u32(this + 4, 10);
        e.mem.set_u32(this + 0x34, 20);
        match c.word(2) {
            1 => e.mem.set_u8(this + 0x2c + 2, 1),
            2 => e.mem.set_u8(this + 0x5c + 2, 1),
            _ => {}
        }
        let state = if c.word(0) == 3 { 2 } else { 1 };
        vec![this, state, 0x1234 + c.word(0), c.word(1)]
    })
    .run()
    .assert_same();

    let configure = |diff: Diff| {
        diff.family(&SHADER).setup(|e, _| {
            setup_stage_world(e);
            let this = e.mem.alloc(0xc0);
            e.mem.write(this, &[0xaa; 0xc0]);
            vec![this]
        })
    };
    Diff::new(entry!(
        0x00e8_91f0,
        d3d_stage_state_pool::stage_state_clear_render_states(Ptr)
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e8_9220,
        d3d_stage_state_pool::stage_state_clear_sampler_states(Ptr)
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e8_9350,
        d3d_stage_state_pool::stage_state_item_construct(Ptr) -> Ptr
    ))
    .with(configure)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_95f0,
        d3d_stage_state_pool::stage_state_pool_init()
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_stage_world(e);
        if c.word(0) == 0 {
            e.register(MEM_ALLOC, |_, _| 0u32.into_ret());
        }
        vec![]
    })
    .goes_by_address(&[0x00a3_11e0])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_9460,
        d3d_stage_state_pool::stage_state_alloc_items(u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_ARRAY_ALLOC, CONSTRUCT_ARRAY])
    .inputs(&[Input::Of(&[1, 3, 0x0200_0000])])
    .setup(|e, c| {
        setup_stage_world(e);
        vec![c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_94b0,
        d3d_stage_state_pool::stage_state_pool_grow(Ptr, u32)
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_ARRAY_ALLOC, CONSTRUCT_ARRAY])
    .inputs(&[Input::Of(&[0, 2, 3])])
    .setup(|e, c| {
        setup_stage_world(e);
        let pool = e.mem.alloc(0x18);
        e.mem.set_u32(pool + 0x10, 2);
        vec![pool, c.word(0)]
    })
    .goes_by_address(&[0x00a3_11e0])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_9630,
        d3d_stage_state_pool::stage_state_pool_acquire() -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_ARRAY_ALLOC, CONSTRUCT_ARRAY])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_stage_world(e);
        let pool = e.mem.alloc(0x18);
        e.mem.set_u32(pool + 0x10, 2);
        if c.word(0) >= 1 {
            let elems = e.mem.alloc(8);
            let item = e.mem.alloc(0xb8);
            e.mem.set_u8(item, u8::from(c.word(0) == 2));
            e.mem.set_u32(elems, item);
            e.mem.set_u32(pool, elems);
            e.mem.set_u32(pool + 4, 2);
            e.mem.set_u32(pool + 8, 1);
        }
        e.mem.set_u32(0x0126_f9a0, pool);
        vec![]
    })
    .goes_by_address(&[0x00a3_11e0])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_9670,
        d3d_stage_state_pool::stage_state_pool_release(Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(&[ADD_UNIQUE])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_stage_world(e);
        let pool = e.mem.alloc(0x18);
        e.mem.set_u32(0x0126_f9a0, pool);
        let item = e.mem.alloc(0xb8);
        e.mem.write(item, &[0x55; 0xb8]);
        e.mem.set_u8(item, u8::from(c.word(0) != 0));
        vec![item]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_9560,
        d3d_stage_state_pool::stage_state_block_destruct(Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_ARRAY_FREE])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_stage_world(e);
        let first = e.mem.alloc(0x0c);
        if c.word(0) >= 1 {
            e.mem.set_u32(first, 0x2004);
        }
        if c.word(0) == 2 {
            let second = e.mem.alloc(0x0c);
            e.mem.set_u32(second, 0x3004);
            e.mem.set_u32(first + 8, second);
        }
        vec![first]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_9440,
        d3d_stage_state_pool::stage_state_block_delete(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_ARRAY_FREE])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_stage_world(e);
        let first = e.mem.alloc(0x0c);
        let second = e.mem.alloc(0x0c);
        e.mem.set_u32(first, 0x4004);
        e.mem.set_u32(first + 8, second);
        vec![first, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_95a0,
        d3d_stage_state_pool::stage_state_pool_destruct(Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_ARRAY_FREE, NI_FREE])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_stage_world(e);
        let pool = e.mem.alloc(0x18);
        e.mem.set_u32(pool, 0x5000);
        e.mem.set_u32(pool + 8, 2);
        if c.word(0) >= 1 {
            let b0 = e.mem.alloc(0x0c);
            e.mem.set_u32(b0, 0x6004);
            if c.word(0) == 2 {
                let b1 = e.mem.alloc(0x0c);
                e.mem.set_u32(b1, 0x7004);
                e.mem.set_u32(b0 + 8, b1);
            }
            e.mem.set_u32(pool + 0x0c, b0);
        }
        vec![pool]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_9740,
        d3d_stage_state_pool::stage_state_pool_shutdown()
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_ARRAY_FREE, NI_FREE])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_stage_world(e);
        if c.word(0) != 0 {
            let pool = e.mem.alloc(0x18);
            let b0 = e.mem.alloc(0x0c);
            e.mem.set_u32(b0, 0x8004);
            e.mem.set_u32(pool, 0x9000);
            e.mem.set_u32(pool + 0x0c, b0);
            e.mem.set_u32(0x0126_f9a0, pool);
        }
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn vb_manager_layout_packers_and_lifecycle() {
    Diff::new(entry!(
        0x00e8_c120,
        d3d_stage_state_pool::vb_manager_layout_vertex_format(
            Ptr, u32, u32, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr, Ptr
        )
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag, Input::Flag, Input::Flag, Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_stage_world(e);
        e.mem
            .set_u32(0x011b_f558, if c.word(3) == 2 { 0 } else { 4 });
        let data = e.mem.alloc(0x30);
        if c.word(0) != 0 {
            e.mem.set_u32(data + 0x24, 0x1000);
        }
        if c.word(1) != 0 {
            e.mem.set_u32(data + 0x28, 0x2000);
        }
        e.mem
            .set_u16(data + 0x0c, if c.word(3) == 0 { 0 } else { 1 });
        let partition = if c.word(2) != 0 {
            let p = e.mem.alloc(0x30);
            e.mem.set_u16(p + 0x20, 3);
            p
        } else {
            0
        };
        let outs = e.mem.alloc(0x20);
        vec![
            0x0e00_1000,
            data,
            partition,
            outs,
            outs + 4,
            outs + 8,
            outs + 12,
            outs + 16,
            outs + 20,
            outs + 24,
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_c570,
        d3d_stage_state_pool::vb_manager_pack_screen_vertices(
            Ptr, u32, u16, u32, u32, u32, u8, u32, u32
        ) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[REMAKE_CHIP, LOCK_VERTICES, MEMCPY])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::F32, Input::F32])
    .float_sweep(8)
    .setup(|e, c| {
        setup_stage_world(e);
        let mode = c.word(0);
        let manager = e.mem.alloc(0x100);
        let staging = e.mem.alloc(0x100);
        e.mem.set_u32(manager + 0x40, staging);
        let buf = e.mem.alloc(8);
        e.mem.set_u32(buf, OBJ_VT);
        let desc_bytes = if mode == 1 { 0x10u32 } else { 0x100 };
        e.register_double(OBJ_SLOT_BASE + 0x34, move |e, a| {
            e.mem.set_u32(a[1], 0x64);
            e.mem.set_u32(a[1] + 0x10, desc_bytes);
            e.mem.set_u32(a[1] + 0x14, 0x144);
            Ret::default()
        });
        if mode == 4 {
            e.register(OBJ_SLOT_BASE + 0x30, |_, _| 0x8876_0001u32.into_ret());
        }
        let record = e.mem.alloc(0x1c);
        e.mem.set_u32(record + 8, buf);
        e.mem.set_u32(record + 0x0c, 0x10);
        e.mem.set_u32(record + 0x10, 0x20);
        e.mem.set_u32(record + 0x14, 0x40);
        let vertices = e.mem.alloc(0x200);
        e.register_double(LOCK_VERTICES, move |_, _| vertices.into_ret());
        e.register_double(REMAKE_CHIP, move |_, _| u32::from(mode != 2).into_ret());
        let records = e.mem.alloc(4);
        e.mem.set_u32(records, record);
        let data = e.mem.alloc(0x30);
        e.mem.set_u32(data + 0x28, records);
        let first_stride = e.mem.alloc(4);
        e.mem.set_u32(data + 0x20, 1);
        e.mem.set_u32(data + 0x24, first_stride);
        let pos = e.mem.alloc(0x10);
        let col = e.mem.alloc(0x20);
        let uv = e.mem.alloc(0x10);
        for i in 0..4u32 {
            e.mem.set_u32(
                pos + 4 * i,
                (if i % 2 == 0 { c.f32(1) } else { c.f32(2) }).to_bits(),
            );
            e.mem.set_u32(
                uv + 4 * i,
                (if i % 2 == 0 { 0.25f32 } else { 0.75f32 }).to_bits(),
            );
        }
        for i in 0..8u32 {
            let v = if i % 2 == 0 {
                c.f32(1).clamp(0.0, 1.0)
            } else {
                0.5f32
            };
            e.mem.set_u32(col + 4 * i, v.to_bits());
        }
        let (count, locked) = match mode {
            0 => (0u32, 0u32),
            3 => (2, e.mem.alloc(0x100)),
            _ => (2, 0),
        };
        vec![manager, data, count, pos, col, uv, 7, record, locked]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_c820,
        d3d_stage_state_pool::vb_manager_pack_skinned_vertices(
            Ptr, u32, u32, u32, u32, u32, u32
        ) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[
        REMAKE_CHIP,
        LOCK_VERTICES,
        GET_TEXTURE_SET,
        MEMCPY,
        VSNPRINTF,
    ])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::F32])
    .float_sweep(6)
    .setup(|e, c| {
        setup_stage_world(e);
        let mode = c.word(0);
        let manager = e.mem.alloc(0x100);
        let staging = e.mem.alloc(0x100);
        e.mem.set_u32(manager + 0x40, staging);
        let buf = e.mem.alloc(8);
        e.mem.set_u32(buf, OBJ_VT);
        let desc_bytes = if mode == 1 || mode == 2 { 0u32 } else { 0x100 };
        e.register_double(OBJ_SLOT_BASE + 0x34, move |e, a| {
            e.mem.set_u32(a[1], 0x64);
            e.mem.set_u32(a[1] + 0x10, desc_bytes);
            e.mem.set_u32(a[1] + 0x14, 0x15a);
            Ret::default()
        });
        if mode == 4 {
            e.register(OBJ_SLOT_BASE + 0x30, |_, _| 0x8876_0001u32.into_ret());
        }
        let record = e.mem.alloc(0x1c);
        e.mem.set_u32(record + 8, buf);
        let vertices = e.mem.alloc(0x200);
        e.register_double(LOCK_VERTICES, move |_, _| vertices.into_ret());
        e.register_double(REMAKE_CHIP, move |_, _| u32::from(mode != 2).into_ret());
        let data = e.mem.alloc(0x30);
        let pos = e.mem.alloc(0x18);
        let norm = e.mem.alloc(0x18);
        let col = e.mem.alloc(0x20);
        let uvs = e.mem.alloc(0x10);
        for i in 0..6u32 {
            e.mem.set_f32(pos + 4 * i, (i + 1) as f32);
            e.mem.set_f32(norm + 4 * i, 0.25 * i as f32);
        }
        for i in 0..8u32 {
            e.mem
                .set_f32(col + 4 * i, if i % 2 == 0 { 0.5 } else { 1.0 });
        }
        for i in 0..4u32 {
            e.mem.set_f32(uvs + 4 * i, 0.125 * (i + 1) as f32);
        }
        e.mem.set_u32(data + 0x20, pos);
        e.mem.set_u32(data + 0x24, norm);
        e.mem.set_u32(data + 0x28, col);
        e.mem.set_u16(data + 0x0c, 1);
        e.register_double(GET_TEXTURE_SET, move |_, _| uvs.into_ret());
        let part = e.mem.alloc(0x30);
        let weight_count = if mode == 1 { 4u16 } else { 3u16 };
        e.mem.set_u16(part + 0x1c, 2);
        e.mem.set_u16(part + 0x20, weight_count);
        let indices = e.mem.alloc(8);
        e.mem.set_u16(indices, 1);
        e.mem.set_u16(indices + 2, 0);
        e.mem.set_u32(part + 0x0c, indices);
        let weights = e.mem.alloc(0x20);
        let w = c.f32(1).clamp(0.0, 0.5);
        for i in 0..8u32 {
            let val = if i == 0 { w } else { 0.25f32 };
            e.mem.set_u32(weights + 4 * i, val.to_bits());
        }
        e.mem.set_u32(part + 8, weights);
        let stream = e.mem.alloc(0x30);
        let first_stride = e.mem.alloc(4);
        let recs = e.mem.alloc(4);
        e.mem.set_u32(recs, record);
        e.mem.set_u32(stream + 0x20, 1);
        e.mem.set_u32(stream + 0x24, first_stride);
        e.mem.set_u32(stream + 0x28, recs);
        e.mem.set_u32(part + 0x28, stream);
        let locked = if mode == 3 { e.mem.alloc(0x100) } else { 0 };
        vec![manager, data, 0, part, 0x0f, record, locked]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_cd60,
        d3d_stage_state_pool::vb_manager_clear_primary_map(Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_DELETE, MAP_REMOVE_ALL])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_stage_world(e);
        let this = e.mem.alloc(0x40);
        let buckets = e.mem.alloc(8);
        e.mem.set_u32(this + 0x0c + 4, 2);
        e.mem.set_u32(this + 0x0c + 8, buckets);
        if c.word(0) != 0 {
            let held = e.mem.alloc(8);
            e.mem.set_u32(held, OBJ_VT);
            let entry = e.mem.alloc(0x3c);
            e.mem.set_u32(entry + 0x20, held);
            e.mem.set_u32(entry + 0x10, held);
            let record = e.mem.alloc(0x1c);
            e.mem.set_u32(record + 8, entry);
            e.mem.set_u32(buckets + 4, 0x0e0a_0000);
            e.register_double(MAP_GET_NEXT, move |e, a| {
                e.mem.set_u32(a[1], 0);
                e.mem.set_u32(a[3], record);
                Ret::default()
            });
        }
        vec![this]
    })
    .goes_by_address(&[0x00b5_7f20])
    .run()
    .assert_same();

    let configure = |diff: Diff| {
        diff.family(&SHADER)
            .goes_by_address(&[MAP_REMOVE_ALL, NI_FREE])
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                setup_stage_world(e);
                let map = e.mem.alloc(0x10);
                e.mem.set_u32(map + 8, 0x0e0b_0000);
                vec![map, c.word(0)]
            })
    };
    Diff::new(entry!(
        0x00e8_ce30,
        d3d_stage_state_pool::vb_info_map_base_delete(Ptr, u32) -> Ptr
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e8_ce70,
        d3d_stage_state_pool::vb_info_map_delete(Ptr, u32) -> Ptr
    ))
    .with(configure)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_d0e0,
        d3d_stage_state_pool::vb_manager_construct(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_ALLOC, MEMSET, MAP_REMOVE_ALL])
    .setup(|e, _| {
        setup_stage_world(e);
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let this = e.mem.alloc(0x100);
        e.mem.set_u32(this + 0x3c, 7);
        vec![this, dev]
    })
    .run()
    .assert_same();

    let setup_vb_mgr = |e: &mut Engine| -> u32 {
        setup_stage_world(e);
        e.register(OBJ_SLOT_BASE + 4, |_, a| a[1].into_ret());
        let this = e.mem.alloc(0x100);
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        e.mem.set_u32(this + 8, dev);
        e.mem.set_u32(this + 0x40, 0x4040);
        for offset in [0x0cu32, 0x1c, 0x2c] {
            let buckets = e.mem.alloc(0x10);
            e.mem.set_u32(this + offset, OBJ_VT);
            e.mem.set_u32(this + offset + 4, 4);
            e.mem.set_u32(this + offset + 8, buckets);
        }
        let buckets = e.mem.u32(this + 0x0c + 8);
        let n0 = e.mem.alloc(0x0c);
        let n1 = e.mem.alloc(0x0c);
        e.mem.set_u32(n0 + 4, 1);
        e.mem.set_u32(n1 + 4, 3);
        let rec = e.mem.alloc(0x1c);
        let entry = e.mem.alloc(0x3c);
        e.mem.set_u32(entry + 0x20, dev);
        e.mem.set_u32(rec + 0x10, entry);
        e.mem.set_u32(n0 + 8, rec);
        e.mem.set_u32(buckets + 4, n0);
        e.mem.set_u32(buckets + 0x0c, n1);
        this
    };

    Diff::new(entry!(
        0x00e8_ceb0,
        d3d_stage_state_pool::vb_manager_destruct(Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_DELETE, MAP_REMOVE_ALL, NI_FREE])
    .setup(move |e, _| vec![setup_vb_mgr(e)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_d200,
        d3d_stage_state_pool::vb_manager_delete(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_DELETE, MAP_REMOVE_ALL, NI_FREE])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(move |e, c| vec![setup_vb_mgr(e), c.word(0)])
    .run()
    .assert_same();
}

#[test]
fn fragment_shader_stage_setup_and_construct() {
    Diff::new(entry!(
        0x00e8_d890,
        d3d_stage_state_pool::fragment_shader_setup_texture_stage(Ptr, u32, u32, u32)
    ))
    .family(&SHADER)
    .goes_by_address(&[SHADER_MAP_AT, STAGE_COORD_INDEX])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7]), Input::Flag])
    .setup(|e, c| {
        setup_stage_world(e);
        e.register(STAGE_COORD_INDEX, |_, _| 0x1234_5678u32.into_ret());
        let shader = e.mem.alloc(0x40);
        e.mem.set_u32(shader + 0x18, 0x99);
        let stage = e.mem.alloc(0x68);
        let cache = e.mem.alloc(0xb8);
        e.mem.set_u32(stage + 0x10, cache);
        e.mem.set_u16(0x0126_f958 + 2 * 0x0b, 3);
        let prop = e.mem.alloc(0x34);
        let maps = e.mem.alloc(0x40);
        let m = e.mem.alloc(0x10);
        e.mem.set_u16(m + 4, 0x2a5c);
        e.mem.set_u32(m + 8, 0x0e0e_0000);
        e.mem.set_u32(maps + 8, m);
        e.mem.set_u32(maps + 0x20, m);
        e.mem.set_u32(prop + 0x20, maps);
        e.mem.set_u16(prop + 0x26, 9);
        let sm_arr = e.mem.alloc(0x10);
        e.mem.set_u16(sm_arr + 0x0a, 2);
        e.mem.set_u32(prop + 0x2c, sm_arr);
        e.register_double(SHADER_MAP_AT, move |_, _| m.into_ret());
        let effects = e.mem.alloc(0x24);
        let light = e.mem.alloc(0x138);
        e.mem.set_u8(light + 0x9c, 1);
        e.mem.set_u32(light + 0x124, 0x0e0d_0000);
        e.mem.set_u32(light + 0x128, 2);
        e.mem.set_u32(light + 0x12c, 1);
        e.mem.set_u32(0x0126_f738, 0x0e55_0000);
        e.register(0x0e55_0000, |_, _| Ret::default());
        e.mem.set_u32(effects + 0x18, light);
        e.mem.set_u32(effects + 0x1c, light);
        let node = e.mem.alloc(8);
        e.mem.set_u32(node + 4, light);
        e.mem.set_u32(effects + 0x10, node);
        e.mem.set_u32(effects + 0x14, node);
        let mod_bits = if c.word(1) != 0 { 0x1000_0000 } else { 0 };
        let (kind, word) = match c.word(0) {
            0 => (0u16, 0u32),
            1 => (0, mod_bits | 0x0040_0000),
            2 => (0, mod_bits | 0x0100_0000),
            3 => (0, mod_bits | 0x0200_0001),
            4 => (0x0500, mod_bits),
            5 => (0x0600, mod_bits),
            6 => (0x0700, mod_bits),
            _ => (0x0800, mod_bits),
        };
        e.mem.set_u16(stage + 0x5c, kind);
        e.mem.set_u32(stage + 0x0c, word);
        vec![shader, stage, prop, effects]
    })
    .family(&engine_core::typed::leaf::LEAVES)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_db90,
        d3d_stage_state_pool::fragment_shader_construct(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[ENTRY_CONSTRUCT, ENTRY_ASSIGN, NI_SHADER_CONSTRUCT])
    .setup(|e, _| {
        setup_stage_world(e);
        let this = e.mem.alloc(0x60);
        e.mem.write(this, &[0xbb; 0x60]);
        vec![this, 0x0e0c_0000]
    })
    .run()
    .assert_same();
}
