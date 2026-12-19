//! Differential tests for `NiDX9SystemDesc` / `NiDX9PixelFormat` / `NiD3DDefaultShader`
//! (`d3d_system_desc`, 33) and `NiD3DRenderStateGroup` / `NiD3DShader` pipeline helpers
//! (`d3d_render_state_group`, 33) (`gamebryo-061`, 66 functions).

use super::d3d_shaders_core::{setup_base, OBJ_SLOT_BASE, OBJ_VT};
use crate::configure::Configure;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::{entry, Engine};
use engine_typed::shader::{d3d_render_state_group as rsg, d3d_system_desc as sys, SHADER};

const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_ARRAY_ALLOC: u32 = 0x00aa_1420;
const NI_DELETE: u32 = 0x00aa_1460;
const NI_ARRAY_FREE: u32 = 0x00aa_1490;
const MEM_ALLOC: u32 = 0x00aa_3e40;
const MEM_FREE: u32 = 0x00aa_4060;
const MEMSET: u32 = 0x00ec_61c0;
const LOCK_ACQUIRE: u32 = 0x0040_fbf0;
const CONSTRUCT_ARRAY: u32 = 0x0040_1050;
const POOL_REFILL: u32 = 0x0043_a080;
const CELL_FREE: u32 = 0x004d_cbe0;
const LIST_REMOVE_ALL: u32 = 0x004e_d900;
const SET_REALLOC: u32 = 0x00a3_11e0;
const MAP_GET_AT: u32 = 0x00a5_3c30;
const ADD_EXTRA_UNNAMED: u32 = 0x00a5_bca0;
const GET_EXTRA_DATA: u32 = 0x00a5_bdd0;
const REMOVE_EXTRA_DATA: u32 = 0x00a5_be90;
const CHANNEL_MASK: u32 = 0x00a6_2190;
const FORMAT_GET_BITS: u32 = 0x00a7_7980;
const PIXEL_FORMAT_INIT: u32 = 0x00a7_cca0;
const NI_SHADER_CONSTRUCT: u32 = 0x00a8_f440;
const NI_SHADER_DESTRUCT: u32 = 0x00a8_f490;
const ARRAY_SET_SIZE: u32 = 0x00a9_0180;
const MAP_SET_AT: u32 = 0x00b5_7ea0;
const MAP_REMOVE_ALL: u32 = 0x00b6_01a0;
const DRAW_LIST_REMOVE: u32 = 0x00b7_1300;
const ARRAY_SET_AT: u32 = 0x00ba_3aa0;
const POOL_ADD_UNIQUE: u32 = 0x00e7_ec00;
const STAGE_RELEASE_DEL: u32 = 0x00e7_ecd0;
const PASS_LOAD: u32 = 0x00e8_04d0;
const SCM_EXTRA_CONSTRUCT: u32 = 0x00ee_8910;

pub(super) fn setup_sys(e: &mut Engine) -> u32 {
    let empty = setup_base(e);
    e.map(0x0110_1000, 0x1000);
    e.map(0x011b_f000, 0x1000);
    e.map(0x011c_5000, 0x1000);
    e.map(0x0126_f000, 0x1000);
    e.mem.set_u32(0x0110_1294, 16);
    for addr in [
        NI_FREE,
        NI_DELETE,
        NI_ARRAY_FREE,
        MEM_FREE,
        LOCK_ACQUIRE,
        CONSTRUCT_ARRAY,
        CELL_FREE,
        LIST_REMOVE_ALL,
        ADD_EXTRA_UNNAMED,
        REMOVE_EXTRA_DATA,
        PIXEL_FORMAT_INIT,
        NI_SHADER_DESTRUCT,
        MAP_SET_AT,
        MAP_REMOVE_ALL,
        DRAW_LIST_REMOVE,
        POOL_ADD_UNIQUE,
        STAGE_RELEASE_DEL,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(NI_SHADER_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(SCM_EXTRA_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(MEM_ALLOC, |e, a| e.mem.alloc(a[1].max(4)).into_ret());
    e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    e.register(NI_ARRAY_ALLOC, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    e.register(MEMSET, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1].to_le_bytes()[0]);
        }
        a[0].into_ret()
    });
    e.register(POOL_REFILL, |e, _| {
        let node = e.mem.alloc(0x10);
        e.mem.set_u32(0x011c_5f58, node);
        Ret::default()
    });
    e.register(SET_REALLOC, |e, a| {
        let pool = a[0];
        let cap = a[1].max(1);
        let old = e.mem.u32(pool);
        let used = e.mem.u32(pool + 8);
        let mem = e.mem.alloc(cap * 4);
        if old != 0 {
            for i in 0..used.min(cap) {
                let v = e.mem.u32(old + i * 4);
                e.mem.set_u32(mem + i * 4, v);
            }
        }
        e.mem.set_u32(pool, mem);
        e.mem.set_u32(pool + 4, cap);
        Ret::default()
    });
    e.register(ARRAY_SET_SIZE, |e, a| {
        let arr = a[0];
        let new_size = a[1];
        let old = e.mem.u32(arr + 4);
        let old_len = u32::from(e.mem.u16(arr + 0x0a));
        let mem = if new_size != 0 {
            e.mem.alloc(new_size * 4)
        } else {
            0
        };
        if old != 0 && mem != 0 {
            for i in 0..old_len.min(new_size) {
                let v = e.mem.u32(old + i * 4);
                e.mem.set_u32(mem + i * 4, v);
            }
        }
        e.mem.set_u32(arr + 4, mem);
        e.mem
            .set_u16(arr + 8, u16::try_from(new_size).unwrap_or(u16::MAX));
        Ret::default()
    });
    e.register(ARRAY_SET_AT, |e, a| {
        let arr = a[0];
        let idx = a[1];
        let val = e.mem.u32(a[2]);
        let elems = e.mem.u32(arr + 4);
        if elems != 0 {
            e.mem.set_u32(elems + idx * 4, val);
            if idx >= u32::from(e.mem.u16(arr + 0x0a)) {
                e.mem
                    .set_u16(arr + 0x0a, u16::try_from(idx + 1).unwrap_or(u16::MAX));
            }
        }
        Ret::default()
    });
    empty
}

#[test]
fn system_desc_packers_formats_and_rt_helpers() {
    Diff::new(entry!(0x00e7_a640, sys::packer_part_construct(Ptr) -> Ptr))
        .family(&SHADER)
        .setup(|e, _| vec![e.mem.alloc(0x14)])
        .run()
        .assert_same();

    Diff::new(entry!(0x00e7_a860, sys::packer_table_init() -> bool))
        .family(&SHADER)
        .goes_by_address(&[NI_NEW, ARRAY_SET_SIZE, ARRAY_SET_AT])
        .inputs(&[Input::Flag])
        .expect_stops(|c| c.word(0) == 0)
        .setup(|e, c| {
            setup_sys(e);
            if c.word(0) == 0 {
                let tbl = e.mem.alloc(0x10);
                e.mem.set_u16(tbl + 0x0a, 0x12);
                e.mem.set_u32(0x0126_f550, tbl);
                e.register(MEM_ALLOC, |_, _| 0u32.into_ret());
            }
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e7_a760, sys::packer_table_populate() -> bool))
        .family(&SHADER)
        .goes_by_address(&[NI_NEW, ARRAY_SET_SIZE, ARRAY_SET_AT])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_sys(e);
            let tbl = e.mem.alloc(0x10);
            e.mem.set_u16(tbl + 0xe, 1);
            if c.word(0) != 0 {
                e.mem.set_u16(tbl + 0x0a, 0x12);
            }
            e.mem.set_u32(0x0126_f550, tbl);
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e7_a6a0, sys::packer_table_shutdown()))
        .family(&SHADER)
        .goes_by_address(&[NI_FREE, NI_DELETE])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_sys(e);
            let tbl = e.mem.alloc(0x10);
            e.mem.set_u32(tbl, OBJ_VT);
            if c.word(0) != 0 {
                let outer = e.mem.alloc(8);
                let part = e.mem.alloc(0x14);
                let inner = e.mem.alloc(8);
                e.mem.set_u32(part + 8, inner);
                e.mem.set_u16(part + 0xe, 2);
                e.mem.set_u32(outer, part);
                e.mem.set_u32(tbl + 4, outer);
                e.mem.set_u16(tbl + 0x0a, 2);
            }
            e.mem.set_u32(0x0126_f550, tbl);
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e7_a8b0,
        sys::depth_stencil_format_bits(u32, Ptr, Ptr)
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[
        0, 0x46, 0x47, 0x49, 0x4b, 0x4d, 0x4f, 0x50, 0x51,
    ])])
    .setup(|e, c| vec![c.word(0), e.mem.alloc(4), e.mem.alloc(4)])
    .run()
    .assert_same();

    Diff::new(entry!(0x00e7_acb0, sys::d3d_format_bit_size(i32) -> i32))
        .family(&SHADER)
        .inputs(&[Input::Of(&[
            0,
            0x14,
            0x15,
            0x17,
            0x1a,
            0x1c,
            0x28,
            0x33,
            0x3e,
            0x4b,
            0x6e,
            0x70,
            0x71,
            0x72,
            0x73,
            0x74,
            0x3154_5844,
            0x3354_5844,
            0x4247_5247,
            0x7fff,
        ])])
        .setup(|_, c| vec![c.word(0)])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e7_ade0,
        sys::display_format_choose_depth_stencil(Ptr, u32, i32, i32) -> u32
    ))
    .family(&SHADER)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[0, 16, 24, 32]),
        Input::Of(&[0, 1, 8]),
    ])
    .setup(|e, c| {
        setup_sys(e);
        for (i, &fmt) in [0x46u32, 0x47, 0x49, 0x4b, 0x4d, 0x4f, 0x50, 0x46, 0x4b]
            .iter()
            .enumerate()
        {
            e.mem
                .set_u32(0x011b_f140 + u32::try_from(i).unwrap_or(0) * 4, fmt);
        }
        let info = e.mem.alloc(0x18);
        e.mem.set_u32(info, 0x16);
        let rt = e.mem.alloc(0x48);
        if c.word(0) >= 1 {
            e.mem.set_u8(rt + 4 + 3, 1);
            e.mem.set_u8(rt + 4 + 4, 1);
            e.mem.set_u8(rt + 4, 1);
        }
        let found = c.word(0) != 0;
        e.register_double(MAP_GET_AT, move |e, a| {
            if found {
                e.mem.set_u32(a[2], rt);
                1u32.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        vec![info, 0x15, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_af60,
        sys::mode_desc_closest_refresh_rate(Ptr, u32) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 55, 60, 72, 120])])
    .setup(|e, c| {
        let md = e.mem.alloc(0x1c);
        let n0 = e.mem.alloc(0xc);
        let n1 = e.mem.alloc(0xc);
        let n2 = e.mem.alloc(0xc);
        e.mem.set_u32(n0 + 8, 60);
        e.mem.set_u32(n1 + 8, 75);
        e.mem.set_u32(n2 + 8, 100);
        e.mem.set_u32(n0, n1);
        e.mem.set_u32(n1, n2);
        e.mem.set_u32(md + 0x10, n0);
        vec![md, c.word(0)]
    })
    .run()
    .assert_same();

    let configure = |diff: Diff| {
        diff.family(&SHADER)
            .goes_by_address(&[NI_FREE, NI_DELETE, MAP_REMOVE_ALL])
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                setup_sys(e);
                let obj = e.mem.alloc(0x14);
                let block = e.mem.alloc(0x10);
                e.mem.set_u32(obj + 4, block);
                let block = e.mem.alloc(0x10);
                e.mem.set_u32(obj + 8, block);
                vec![obj, c.word(0)]
            })
    };
    Diff::new(entry!(0x00e7_afc0, sys::rt_info_map_base_delete(Ptr, u32) -> Ptr))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e7_b000, sys::rt_info_map_delete(Ptr, u32) -> Ptr))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e7_b200, sys::mode_desc_array_delete(Ptr, u32) -> Ptr))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e7_b230, sys::adapter_desc_array_delete(Ptr, u32) -> Ptr))
        .with(configure)
        .run()
        .assert_same();

    Diff::new(entry!(0x00e7_b040, sys::display_format_info_destruct(Ptr)))
        .family(&SHADER)
        .goes_by_address(&[NI_FREE, NI_DELETE, MAP_REMOVE_ALL])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_sys(e);
            let this = e.mem.alloc(0x18);
            e.mem.set_u32(this + 8, OBJ_VT);
            if c.word(0) != 0 {
                let b = e.mem.alloc(4);
                let node = e.mem.alloc(0x10);
                let block = e.mem.alloc(0x48);
                e.mem.set_u32(node + 8, block);
                e.mem.set_u32(b, node);
                e.mem.set_u32(this + 8 + 4, 1);
                e.mem.set_u32(this + 8 + 8, b);
            }
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e7_b0f0,
        sys::device_desc_choose_depth_stencil(Ptr, u32, u32, u32, u32) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        setup_sys(e);
        e.mem.set_u32(0x011b_f140, 0x4b);
        let dev = e.mem.alloc(0x144);
        let info = e.mem.alloc(0x18);
        e.mem.set_u32(info, 0x16);
        let node = e.mem.alloc(0xc);
        e.mem.set_u32(node + 8, info);
        e.mem.set_u32(dev + 0x134, node);
        let rt = e.mem.alloc(0x48);
        e.mem.set_u8(rt + 4, 1);
        e.register_double(MAP_GET_AT, move |e, a| {
            e.mem.set_u32(a[2], rt);
            1u32.into_ret()
        });
        let fmt = if c.word(0) == 0 { 0x99 } else { 0x16 };
        vec![dev, c.word(0), fmt, 0x15, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_b260,
        sys::display_format_info_construct(Ptr, u32, u32, u32, u32, u8, u8) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_ALLOC, NI_NEW, MEMSET, MAP_SET_AT])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_sys(e);
        let d3d = e.mem.alloc(8);
        e.mem.set_u32(d3d, OBJ_VT);
        let fail = c.word(0) == 0;
        e.register_double(OBJ_SLOT_BASE + 0x28, move |_, _| {
            (if fail { 0x8000_4005u32 } else { 0 }).into_ret()
        });
        e.register_double(OBJ_SLOT_BASE + 0x30, move |_, _| {
            (if fail { 0x8000_4005u32 } else { 0 }).into_ret()
        });
        e.register_double(OBJ_SLOT_BASE + 0x2c, move |e, a| {
            if !fail && a[6] != 0 {
                e.mem.set_u32(a[6], 2);
            }
            (if fail { 0x8000_4005u32 } else { 0 }).into_ret()
        });
        vec![e.mem.alloc(0x18), d3d, 0, 1, 0x16, 1, 1]
    })
    .goes_by_address(&[0x004d_cbe0])
    .run()
    .assert_same();

    Diff::new(entry!(0x00e7_b550, sys::device_desc_destruct(Ptr)))
        .family(&SHADER)
        .goes_by_address(&[NI_FREE, NI_DELETE, MAP_REMOVE_ALL, CELL_FREE])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_sys(e);
            let dev = e.mem.alloc(0x144);
            if c.word(0) != 0 {
                let info = e.mem.alloc(0x18);
                let node = e.mem.alloc(0xc);
                e.mem.set_u32(node + 8, info);
                e.mem.set_u32(dev + 0x134, node);
            }
            vec![dev]
        })
        .goes_by_address(&[0x00b7_1300])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e7_b590,
        sys::device_desc_construct(Ptr, u32, u32, u32, u32, Ptr) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[
        NI_ALLOC,
        NI_NEW,
        MEMSET,
        MAP_SET_AT,
        LOCK_ACQUIRE,
        CELL_FREE,
    ])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_sys(e);
        let d3d = e.mem.alloc(8);
        e.mem.set_u32(d3d, OBJ_VT);
        let has_mode = c.word(0) != 0;
        e.register_double(OBJ_SLOT_BASE + 0x18, move |_, _| {
            u32::from(has_mode).into_ret()
        });
        e.register(OBJ_SLOT_BASE + 0x1c, |e, a| {
            e.mem.set_u32(a[4] + 0xc, 0x16);
            0u32.into_ret()
        });
        e.register(OBJ_SLOT_BASE + 0x24, |_, _| 0u32.into_ret());
        e.register(OBJ_SLOT_BASE + 0x28, |_, _| 0x8000_4005u32.into_ret());
        let fmts = e.mem.alloc(0xc);
        let fnode = e.mem.alloc(0xc);
        e.mem.set_u32(fnode + 8, 0x16);
        e.mem.set_u32(fmts, fnode);
        vec![e.mem.alloc(0x144), d3d, 0, 1, 0x16, fmts]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_b7d0,
        sys::adapter_desc_construct(Ptr, u32, u32, Ptr) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[
        NI_ALLOC,
        NI_NEW,
        MEMSET,
        MAP_SET_AT,
        LOCK_ACQUIRE,
        ARRAY_SET_SIZE,
        CELL_FREE,
    ])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_sys(e);
        let d3d = e.mem.alloc(8);
        e.mem.set_u32(d3d, OBJ_VT);
        let n_modes = if c.word(0) != 0 { 2u32 } else { 0u32 };
        e.register_double(OBJ_SLOT_BASE + 0x18, move |_, _| n_modes.into_ret());
        e.register(OBJ_SLOT_BASE + 0x1c, |e, a| {
            e.mem.set_u32(a[4], 800);
            e.mem.set_u32(a[4] + 4, 600);
            e.mem.set_u32(a[4] + 8, 60 + a[3] * 15);
            e.mem.set_u32(a[4] + 0xc, 0x16);
            0u32.into_ret()
        });
        e.register(OBJ_SLOT_BASE + 0x20, |e, a| {
            e.mem.set_u32(a[2] + 0xc, 0x16);
            0u32.into_ret()
        });
        e.register(OBJ_SLOT_BASE + 0x24, |_, _| 0x8000_4005u32.into_ret());
        e.register(OBJ_SLOT_BASE + 0x28, |_, _| 0x8000_4005u32.into_ret());
        let fmts = e.mem.alloc(0xc);
        let fnode = e.mem.alloc(0xc);
        e.mem.set_u32(fnode + 8, 0x16);
        e.mem.set_u32(fmts, fnode);
        vec![e.mem.alloc(0x468), d3d, 0, fmts]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e7_bb50, sys::adapter_desc_destruct(Ptr)))
        .family(&SHADER)
        .goes_by_address(&[
            NI_FREE,
            NI_DELETE,
            MAP_REMOVE_ALL,
            CELL_FREE,
            DRAW_LIST_REMOVE,
        ])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_sys(e);
            let adapter = e.mem.alloc(0x468);
            if c.word(0) != 0 {
                let d1 = e.mem.alloc(0x144);
                let d2 = e.mem.alloc(0x144);
                e.mem.set_u32(adapter + 0x460, d1);
                e.mem.set_u32(adapter + 0x464, d2);
                let md = e.mem.alloc(0x1c);
                let elems = e.mem.alloc(8);
                e.mem.set_u32(elems, md);
                e.mem.set_u32(adapter + 0x450 + 4, elems);
                e.mem.set_u16(adapter + 0x450 + 0xa, 1);
            }
            vec![adapter]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e7_bbf0,
        sys::system_desc_enumerate_adapters(Ptr, u32, Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(&[
        NI_ALLOC,
        NI_NEW,
        MEMSET,
        MAP_SET_AT,
        LOCK_ACQUIRE,
        ARRAY_SET_SIZE,
    ])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_sys(e);
        let d3d = e.mem.alloc(8);
        e.mem.set_u32(d3d, OBJ_VT);
        let count = c.word(0);
        e.register_double(OBJ_SLOT_BASE + 0x10, move |_, _| count.into_ret());
        e.register(OBJ_SLOT_BASE + 0x18, |_, _| 0u32.into_ret());
        e.register(OBJ_SLOT_BASE + 0x24, |_, _| 0x8000_4005u32.into_ret());
        e.register(OBJ_SLOT_BASE + 0x28, |_, _| 0x8000_4005u32.into_ret());
        let sd = e.mem.alloc(0x14);
        let block = e.mem.alloc(0x10);
        e.mem.set_u32(sd + 8, block);
        e.mem.set_u16(sd + 0xc, 2);
        let fmts = e.mem.alloc(0xc);
        vec![sd, d3d, fmts]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e7_bcd0, sys::system_desc_destruct(Ptr)))
        .family(&SHADER)
        .goes_by_address(&[
            NI_FREE,
            NI_DELETE,
            MAP_REMOVE_ALL,
            CELL_FREE,
            DRAW_LIST_REMOVE,
        ])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_sys(e);
            let sd = e.mem.alloc(0x14);
            if c.word(0) != 0 {
                let ad = e.mem.alloc(0x468);
                let elems = e.mem.alloc(8);
                e.mem.set_u32(elems, ad);
                e.mem.set_u32(sd + 8, elems);
                e.mem.set_u16(sd + 0xe, 1);
            }
            vec![sd]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e7_bd20,
        sys::d3d_format_from_pixel_format(Ptr) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[FORMAT_GET_BITS, CHANNEL_MASK])
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]),
        Input::Of(&[8, 16, 24, 32, 64, 128]),
        Input::Flag,
    ])
    .setup(|e, c| {
        setup_sys(e);
        let pf = e.mem.alloc(0x44);
        if c.word(2) == 0 {
            e.mem.set_u32(pf + 0xc, 0x15);
        } else {
            e.mem.set_u32(pf + 0xc, u32::MAX);
            e.mem.set_u32(pf + 4, c.word(0));
            e.mem.set_u8(pf + 1, c.word(1).to_le_bytes()[0]);
            e.mem.set_u8(pf + 0x14, 0);
            e.mem.set_u8(pf + 0x1c, 1);
            e.mem.set_u8(pf + 0x24, 2);
            e.mem.set_u8(pf + 0x2c, 3);
        }
        e.register(CHANNEL_MASK, |_, a| {
            match a[1] {
                0 => 0x00ff_0000u32,
                1 => 0x0000_ff00,
                2 => 0x0000_00ff,
                _ => 0xff00_0000,
            }
            .into_ret()
        });
        e.register(FORMAT_GET_BITS, |_, _| 8u32.into_ret());
        vec![pf]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_c1e0,
        sys::init_pixel_format_from_d3d(u32, Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(&[PIXEL_FORMAT_INIT])
    .inputs(&[Input::Of(&[
        0x14,
        0x15,
        0x16,
        0x17,
        0x18,
        0x19,
        0x1a,
        0x1b,
        0x1c,
        0x1d,
        0x1e,
        0x1f,
        0x20,
        0x21,
        0x22,
        0x23,
        0x24,
        0x28,
        0x29,
        0x32,
        0x33,
        0x3c,
        0x3d,
        0x3e,
        0x3f,
        0x40,
        0x6e,
        0x6f,
        0x70,
        0x71,
        0x72,
        0x73,
        0x74,
        0x3154_5844,
        0x3254_5844,
        0x3354_5844,
        0x3454_5844,
        0x3554_5844,
        0x9999,
    ])])
    .setup(|e, c| {
        setup_sys(e);
        e.map(0x011a_b000, 0x1000);
        for address in (0x011a_a000..0x011a_c000).step_by(4) {
            e.mem.set_u32(address, address);
        }
        vec![c.word(0), e.mem.alloc(0x44)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_c500,
        sys::create_pixel_format_from_d3d(u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[PIXEL_FORMAT_INIT])
    .inputs(&[Input::Flag])
    .expect_stops(|c| c.word(0) == 0)
    .setup(|e, c| {
        setup_sys(e);
        e.register(PIXEL_FORMAT_INIT, |_, a| a[0].into_ret());
        if c.word(0) == 0 {
            e.register(MEM_ALLOC, |_, _| 0u32.into_ret());
        }
        vec![0x15]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e7_c540, sys::default_shader_destruct(Ptr)))
        .family(&SHADER)
        .goes_by_address(&[NI_FREE, NI_SHADER_DESTRUCT])
        .setup(|e, _| {
            let empty = setup_sys(e);
            let this = e.mem.alloc(0x60);
            e.mem.set_u32(this + 8, empty);
            e.mem.set_u32(this + 0x50, 0x3333);
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e7_ca20,
        sys::default_shader_finish_pass_stages(Ptr, Ptr)
    ))
    .family(&SHADER)
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(&[STAGE_RELEASE_DEL])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_sys(e);
        e.mem.set_u32(0x011b_f558, 8);
        e.mem.set_u32(0x011b_f55c, 8);
        e.mem.set_u32(0x011b_f560, 8);
        e.mem.set_u32(0x0126_f734, 1);
        let pass = e.mem.alloc(0x68);
        let stages = e.mem.alloc(0x20);
        e.mem.set_u32(pass + 0x24, stages);
        e.mem.set_u16(pass + 0x28, 4);
        e.mem
            .set_u32(0x0126_f74c, if c.word(0) != 0 { pass } else { 0 });
        let stage = e.mem.alloc(0x68);
        let block = e.mem.alloc(0xb8);
        e.mem.set_u32(stage + 0x10, block);
        let pool_items = e.mem.alloc(8);
        e.mem.set_u32(pool_items, stage);
        let pool = e.mem.alloc(0x18);
        e.mem.set_u32(pool, pool_items);
        e.mem.set_u32(pool + 4, 2);
        e.mem.set_u32(pool + 8, 1);
        e.mem.set_u32(0x0126_f6cc, pool);
        let this = e.mem.alloc(0x60);
        e.mem.set_u8(this + 0x3c, u8::from(c.word(1) != 0));
        let tex = e.mem.alloc(0x20);
        e.mem.set_u32(tex + 8, 0x5555);
        vec![this, tex]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_cac0,
        sys::default_shader_construct_pipeline(Ptr, Ptr, u32, Ptr, Ptr, u32, u32, u32) -> u32
    ))
    .family(&SHADER)
    .family(&engine_core::typed::leaf::LEAVES)
    .goes_by_address(&[STAGE_RELEASE_DEL])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        setup_sys(e);
        super::setup_rsg_pools(e);
        e.mem.set_u32(0x011b_f558, 8);
        e.mem.set_u32(0x011b_f55c, 8);
        e.mem.set_u32(0x011b_f560, 8);
        e.mem.set_u32(0x0126_f734, 1);
        let pass = e.mem.alloc(0x68);
        let block = e.mem.alloc(0x20);
        e.mem.set_u32(pass + 0x24, block);
        e.mem.set_u16(pass + 0x28, 4);
        e.mem.set_u32(pass + 0x64, 2);
        e.register_double(PASS_LOAD, move |e, a| {
            e.mem.set_u32(a[0], pass);
            Ret::default()
        });
        let stage = e.mem.alloc(0x68);
        let block = e.mem.alloc(0xb8);
        e.mem.set_u32(stage + 0x10, block);
        let pool_items = e.mem.alloc(8);
        e.mem.set_u32(pool_items, stage);
        let pool = e.mem.alloc(0x18);
        e.mem.set_u32(pool, pool_items);
        e.mem.set_u32(pool + 4, 2);
        e.mem.set_u32(pool + 8, 1);
        e.mem.set_u32(0x0126_f6cc, pool);
        let this = e.mem.alloc(0x60);
        let block = e.mem.alloc(0x10);
        let desc = e.mem.alloc(0x20);
        let prop = e.mem.alloc(0x28);
        e.mem.set_u32(desc + 0x14, prop);
        let mode = c.word(0);
        match mode {
            0 => vec![this, 1, 0, 0, desc, 0, 0, 0],
            1 => vec![this, 0, 0, 0, desc, 0, 0, 0],
            2 => vec![this, 1, 0, block, desc, 0, 0, 0],
            3 => {
                e.mem.set_u16(prop + 0x18, 2);
                vec![this, 1, 0, block, desc, 0, 0, 0]
            }
            _ => {
                e.mem.set_u8(block + 7, 1);
                let tex = e.mem.alloc(0x20);
                e.mem.set_u32(tex + 8, 0x7777);
                let arr = e.mem.alloc(8);
                e.mem.set_u32(arr, tex);
                e.mem.set_u32(prop + 0x20, arr);
                e.mem.set_u16(prop + 0x18, 2);
                vec![this, 1, 0, block, desc, 0, 0, 0]
            }
        }
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e7_cc50, sys::clear_render_target_slot(u32, u32)))
        .family(&SHADER)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            setup_sys(e);
            let dev = e.mem.alloc(8);
            e.mem.set_u32(dev, OBJ_VT);
            e.mem.set_u32(0x0126_f580 + 4, 0xabcd);
            vec![dev, c.word(0)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e7_cc90, sys::buffer_data_reset_slot(Ptr) -> bool))
        .family(&SHADER)
        .setup(|e, _| {
            setup_sys(e);
            let this = e.mem.alloc(8);
            e.mem.set_u32(this, OBJ_VT);
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e7_cca0,
        sys::clear_depth_stencil_target(u32) -> bool
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_sys(e);
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        if c.word(0) >= 1 {
            e.mem.set_u32(0x0126_f590, 0x5555);
        }
        let fail = c.word(0) == 2;
        e.register_double(OBJ_SLOT_BASE + 0x9c, move |_, _| {
            (if fail { 0x8000_4005u32 } else { 0 }).into_ret()
        });
        vec![dev]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_ccd0,
        sys::buffer_data_display_present(Ptr) -> bool
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_sys(e);
        let obj = e.mem.alloc(8);
        e.mem.set_u32(obj, OBJ_VT);
        let this = e.mem.alloc(0x60);
        e.mem.set_u32(this + 0x58, obj);
        let fail = c.word(0) != 0;
        e.register_double(OBJ_SLOT_BASE + 0x44, move |_, _| {
            (if fail { 0x8000_4005u32 } else { 0 }).into_ret()
        });
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_ccf0,
        sys::multisample_type_from_kind(u32) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();

    Diff::new(entry!(0x00e7_cd30, sys::buffer_data_get_rtti() -> u32))
        .family(&SHADER)
        .setup(|_, _| vec![])
        .run()
        .assert_same();
}

#[test]
fn render_state_group_and_pools() {
    Diff::new(entry!(0x00e7_ee70, rsg::state_entry_construct(Ptr) -> Ptr))
        .family(&SHADER)
        .setup(|e, _| {
            let p = e.mem.alloc(0x10);
            e.mem.write(p, &[0xaa; 0x10]);
            vec![p]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e7_ee80, rsg::state_block_construct(Ptr) -> Ptr))
        .family(&SHADER)
        .setup(|e, _| {
            let p = e.mem.alloc(0x14);
            e.mem.write(p, &[0xbb; 0x14]);
            vec![p]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e7_eea0,
        rsg::render_state_group_set_renderer(u32)
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_sys(e);
        if c.word(0) == 0 {
            vec![0]
        } else {
            let r = e.mem.alloc(0x900);
            e.mem.set_u32(r + 0x8b8, 0x1234_5678);
            vec![r]
        }
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e7_eed0, rsg::render_state_group_apply(Ptr) -> u32))
        .family(&SHADER)
        .setup(|e, _| {
            setup_sys(e);
            let lib = e.mem.alloc(8);
            e.mem.set_u32(lib, OBJ_VT);
            e.mem.set_u32(0x0126_f714, lib);
            let grp = e.mem.alloc(0x14);
            let e1 = e.mem.alloc(0x10);
            let e2 = e.mem.alloc(0x10);
            e.mem.set_u32(e1, 7);
            e.mem.set_u32(e1 + 4, 1);
            e.mem.set_u32(e2, 9);
            e.mem.set_u32(e2 + 4, 2);
            e.mem.set_u32(e2 + 8, e1);
            e.mem.set_u32(grp + 8, e2);
            let s1 = e.mem.alloc(0x10);
            e.mem.set_u32(s1, 0x1b);
            e.mem.set_u32(s1 + 4, 1);
            e.mem.set_u32(grp + 0x10, s1);
            vec![grp]
        })
        .run()
        .assert_same();

    let configure = |diff: Diff, count_off: u32, last_off: u32| {
        diff.family(&SHADER)
            .inputs(&[Input::Of(&[0, 1, 2])])
            .setup(move |e, c| {
                let grp = e.mem.alloc(0x14);
                let a = e.mem.alloc(0x10);
                let b = e.mem.alloc(0x10);
                let d = e.mem.alloc(0x10);
                e.mem.set_u32(a + 0xc, b);
                e.mem.set_u32(b + 8, a);
                e.mem.set_u32(b + 0xc, d);
                e.mem.set_u32(d + 8, b);
                e.mem.set_u32(grp + count_off, 3);
                e.mem.set_u32(grp + last_off, d);
                let pick = match c.word(0) {
                    0 => a,
                    1 => b,
                    _ => d,
                };
                vec![grp, pick]
            })
    };
    Diff::new(entry!(
        0x00e7_ef80,
        rsg::render_state_group_unlink_unsaved(Ptr, u32)
    ))
    .with(|d| configure(d, 4u32, 8u32))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e7_efc0,
        rsg::render_state_group_unlink_saved(Ptr, u32)
    ))
    .with(|d| configure(d, 0xcu32, 0x10u32))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_f000,
        rsg::render_state_group_find_entry(Ptr, u32, Ptr) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[7, 9, 0x1b, 99])])
    .setup(|e, c| {
        let grp = e.mem.alloc(0x14);
        let e1 = e.mem.alloc(0x10);
        let e2 = e.mem.alloc(0x10);
        e.mem.set_u32(e1, 7);
        e.mem.set_u32(e2, 9);
        e.mem.set_u32(e2 + 8, e1);
        e.mem.set_u32(grp + 8, e2);
        let s1 = e.mem.alloc(0x10);
        e.mem.set_u32(s1, 0x1b);
        e.mem.set_u32(grp + 0x10, s1);
        vec![grp, c.word(0), e.mem.alloc(4)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_f050,
        rsg::entry_pool_block_delete(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_ARRAY_FREE])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_sys(e);
        let b1 = e.mem.alloc(0xc);
        let b2 = e.mem.alloc(0xc);
        e.mem.set_u32(b1, 0x1000);
        e.mem.set_u32(b1 + 8, b2);
        e.mem.set_u32(b2, 0x2000);
        vec![b1, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e7_f070, rsg::entry_pool_block_destruct(Ptr)))
        .family(&SHADER)
        .goes_by_address(&[NI_ARRAY_FREE])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_sys(e);
            let b1 = e.mem.alloc(0xc);
            e.mem.set_u32(b1, 0x1000);
            if c.word(0) != 0 {
                let b2 = e.mem.alloc(0xc);
                e.mem.set_u32(b2, 0x2000);
                e.mem.set_u32(b1 + 8, b2);
            }
            vec![b1]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e7_f0a0,
        rsg::alloc_state_block_array(u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_ARRAY_ALLOC, CONSTRUCT_ARRAY])
    .inputs(&[Input::Of(&[0, 2])])
    .setup(|e, c| {
        setup_sys(e);
        if c.word(0) == 0 {
            e.register(NI_ARRAY_ALLOC, |_, _| 0u32.into_ret());
        }
        vec![c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_f0f0,
        rsg::entry_pool_block_construct(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_ARRAY_ALLOC, CONSTRUCT_ARRAY])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_sys(e);
        if c.word(0) == 1 {
            e.register(NI_ARRAY_ALLOC, |_, _| 0u32.into_ret());
        }
        vec![e.mem.alloc(0xc), if c.word(0) == 0 { 0 } else { 3 }]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e7_f160, rsg::block_pool_grow(Ptr, u32)))
        .family(&SHADER)
        .goes_by_address(&[NI_ARRAY_ALLOC, CONSTRUCT_ARRAY, POOL_ADD_UNIQUE])
        .inputs(&[Input::Flag])
        .expect_stops(|c| c.word(0) == 0)
        .setup(|e, c| {
            setup_sys(e);
            if c.word(0) == 0 {
                e.register(MEM_ALLOC, |_, _| 0u32.into_ret());
            }
            let pool = e.mem.alloc(0x18);
            vec![pool, 2]
        })
        .goes_by_address(&[0x00a3_11e0])
        .run()
        .assert_same();

    Diff::new(entry!(0x00e7_f210, rsg::entry_pool_grow(Ptr, u32)))
        .family(&SHADER)
        .goes_by_address(&[NI_ARRAY_ALLOC, CONSTRUCT_ARRAY, POOL_ADD_UNIQUE])
        .inputs(&[Input::Flag])
        .expect_stops(|c| c.word(0) == 0)
        .setup(|e, c| {
            setup_sys(e);
            if c.word(0) == 0 {
                e.register(MEM_ALLOC, |_, _| 0u32.into_ret());
            }
            let pool = e.mem.alloc(0x18);
            vec![pool, 2]
        })
        .goes_by_address(&[0x00a3_11e0])
        .run()
        .assert_same();

    Diff::new(entry!(0x00e7_f2b0, rsg::render_state_pools_init()))
        .family(&SHADER)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_sys(e);
            if c.word(0) == 0 {
                e.register(MEM_ALLOC, |_, _| 0u32.into_ret());
            }
            vec![]
        })
        .goes_by_address(&[0x00a3_11e0])
        .run()
        .assert_same();

    Diff::new(entry!(0x00e7_f320, rsg::render_state_group_cleanup(Ptr)))
        .family(&SHADER)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_sys(e);
            super::setup_rsg_pools(e);
            let grp = e.mem.alloc(0x14);
            let e1 = e.mem.alloc(0x10);
            let e2 = e.mem.alloc(0x10);
            e.mem.set_u32(grp + 8, e1);
            e.mem.set_u32(grp + 0x10, e2);
            if c.word(0) != 0 {
                let pool = e.mem.u32(0x0126_f71c);
                e.mem.set_u32(pool + 4, 0);
                e.mem.set_u32(pool + 8, 0);
            }
            vec![grp]
        })
        .goes_by_address(&[0x00a3_11e0])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e7_f430,
        rsg::render_state_group_set_state(Ptr, u32, u32, u8)
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        setup_sys(e);
        super::setup_rsg_pools(e);
        let grp = e.mem.alloc(0x14);
        let e1 = e.mem.alloc(0x10);
        e.mem.set_u32(e1, 7);
        e.mem.set_u32(e1 + 4, 1);
        e.mem.set_u32(grp + 4, 1);
        e.mem.set_u32(grp + 8, e1);
        let s1 = e.mem.alloc(0x10);
        e.mem.set_u32(s1, 9);
        e.mem.set_u32(s1 + 4, 2);
        e.mem.set_u32(grp + 0xc, 1);
        e.mem.set_u32(grp + 0x10, s1);
        let state = match c.word(0) {
            0 => 7,
            1 => 9,
            _ => 0x1b,
        };
        vec![grp, state, 42, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_f550,
        rsg::render_state_group_remove_state(Ptr, u32)
    ))
    .family(&SHADER)
    .goes_by_address(&[POOL_ADD_UNIQUE])
    .inputs(&[Input::Of(&[7, 9, 99])])
    .setup(|e, c| {
        setup_sys(e);
        super::setup_rsg_pools(e);
        let grp = e.mem.alloc(0x14);
        let e1 = e.mem.alloc(0x10);
        e.mem.set_u32(e1, 7);
        e.mem.set_u32(grp + 4, 1);
        e.mem.set_u32(grp + 8, e1);
        let s1 = e.mem.alloc(0x10);
        e.mem.set_u32(s1, 9);
        e.mem.set_u32(grp + 0xc, 1);
        e.mem.set_u32(grp + 0x10, s1);
        vec![grp, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_f5d0,
        rsg::render_state_group_get_free() -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_ARRAY_ALLOC, CONSTRUCT_ARRAY, POOL_ADD_UNIQUE])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_sys(e);
        super::setup_rsg_pools(e);
        if c.word(0) == 0 {
            let pool = e.mem.u32(0x0126_f718);
            e.mem.set_u32(pool + 8, 0);
            e.mem.set_u32(pool + 0x10, 1);
            let blk = e.mem.alloc(0x14);
            e.register_double(POOL_ADD_UNIQUE, move |e, a| {
                let p = a[0];
                let elems = e.mem.u32(p);
                let cnt = e.mem.u32(p + 8);
                e.mem.set_u32(elems + cnt * 4, blk);
                e.mem.set_u32(p + 8, cnt + 1);
                Ret::default()
            });
        }
        vec![]
    })
    .goes_by_address(&[0x00a3_11e0])
    .run()
    .assert_same();

    Diff::new(entry!(0x00e7_f610, rsg::render_state_pools_shutdown()))
        .family(&SHADER)
        .goes_by_address(&[NI_FREE, NI_ARRAY_FREE])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_sys(e);
            if c.word(0) != 0 {
                super::setup_rsg_pools(e);
                let bpool = e.mem.u32(0x0126_f718);
                let bchain = e.mem.alloc(0xc);
                let barr = e.mem.alloc(4 + 0x14);
                e.mem.set_u32(barr, 1);
                e.mem.set_u32(bchain, barr + 4);
                e.mem.set_u32(bpool + 0xc, bchain);
                let epool = e.mem.u32(0x0126_f71c);
                let echain = e.mem.alloc(0xc);
                let enext = e.mem.alloc(0xc);
                e.mem.set_u32(echain + 8, enext);
                e.mem.set_u32(epool + 0xc, echain);
            }
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e7_f6b0, rsg::render_state_group_release(Ptr)))
        .family(&SHADER)
        .goes_by_address(&[NI_DELETE, POOL_ADD_UNIQUE])
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            setup_sys(e);
            super::setup_rsg_pools(e);
            if c.word(0) == 0 {
                return vec![0];
            }
            let grp = e.mem.alloc(0x14);
            e.mem.set_u8(grp, u8::from(c.word(0) == 2));
            let ent = e.mem.alloc(0x10);
            e.mem.set_u32(grp + 8, ent);
            vec![grp]
        })
        .goes_by_address(&[0x00a3_11e0])
        .run()
        .assert_same();

    Diff::new(entry!(0x00e7_f750, rsg::delete_state_block_array(u32)))
        .family(&SHADER)
        .goes_by_address(&[NI_ARRAY_FREE])
        .inputs(&[Input::Of(&[0, 2])])
        .setup(|e, c| {
            setup_sys(e);
            super::setup_rsg_pools(e);
            if c.word(0) == 0 {
                return vec![0];
            }
            let blk = e.mem.alloc(4 + 2 * 0x14);
            e.mem.set_u32(blk, 2);
            vec![blk + 4]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e7_f790, rsg::block_pool_block_destruct(Ptr)))
        .family(&SHADER)
        .goes_by_address(&[NI_ARRAY_FREE])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_sys(e);
            super::setup_rsg_pools(e);
            let b1 = e.mem.alloc(0xc);
            if c.word(0) != 0 {
                let b2 = e.mem.alloc(0xc);
                e.mem.set_u32(b1 + 8, b2);
            }
            vec![b1]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e7_f7c0, rsg::pass_get_render_state(Ptr) -> u32))
        .family(&SHADER)
        .setup(|e, _| {
            setup_sys(e);
            e.mem.set_u32(0x0126_f728, 0xdead_beef);
            vec![0]
        })
        .run()
        .assert_same();
}

#[test]
fn d3d_shader_pipeline_and_extra_data() {
    Diff::new(entry!(
        0x00e8_1170,
        rsg::d3d_shader_pre_process_pipeline(Ptr, u32, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag, Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_sys(e);
        let state = e.mem.alloc(8);
        e.mem.set_u32(state, OBJ_VT);
        e.mem.set_u32(0x0126_f714, state);
        let lights = e.mem.alloc(0x23c);
        e.mem.set_u32(lights + 0x20, state);
        let renderer = e.mem.alloc(0x900);
        e.mem.set_u32(renderer + 0x8c8, lights);
        let obj = e.mem.alloc(0x10);
        e.mem.set_u32(obj + 8, 1);
        let arr = e.mem.alloc(4);
        e.mem.set_u32(arr, obj);
        let prop = e.mem.alloc(0x28);
        e.mem.set_u32(prop + 0x20, arr);
        let a4 = e.mem.alloc(0x20);
        e.mem.set_u32(a4 + 0x14, prop);
        let this = e.mem.alloc(0x40);
        e.mem.set_u8(this + 0x10, u8::from(c.word(0) != 0));
        e.mem.set_u32(this + 0x18, renderer);
        e.mem.set_u32(this + 0x1c, state);
        e.mem.set_u8(this + 0x24, u8::from(c.word(1) != 0));
        e.mem.set_u8(this + 0x25, u8::from(c.word(1) != 0));
        if c.word(2) != 0 {
            let grp = e.mem.alloc(0x14);
            let ent = e.mem.alloc(0x10);
            e.mem.set_u32(grp + 8, ent);
            e.mem.set_u32(this + 0x2c, grp);
        }
        vec![this, 1, 2, 3, a4, 5, 6, 7]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_11d0,
        rsg::d3d_shader_setup_programs(Ptr, u32, u32, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[GET_EXTRA_DATA])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_sys(e);
        let extra = e.mem.alloc(0x28);
        e.mem.set_u32(extra + 0x18, 5);
        e.mem.set_u32(extra + 0x20, 6);
        let found_extra = c.word(0) != 0;
        e.register_double(GET_EXTRA_DATA, move |_, _| {
            (if found_extra { extra } else { 0 }).into_ret()
        });
        let pass = e.mem.alloc(0x68);
        e.mem.set_u32(pass, OBJ_VT);
        e.mem.set_u32(pass + 0x44, 0x1111);
        e.mem.set_u32(pass + 0x5c, 0x2222);
        e.mem.set_u32(0x0126_f74c, pass);
        let map = e.mem.alloc(8);
        e.mem.set_u32(map, OBJ_VT);
        let own = e.mem.alloc(8);
        e.mem.set_u32(own, OBJ_VT);
        let state = e.mem.alloc(8);
        e.mem.set_u32(state, OBJ_VT);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x1c, state);
        e.mem.set_u32(this + 0x28, own);
        e.mem.set_u32(this + 0x30, map);
        e.mem.set_u32(this + 0x34, map);
        e.mem.set_u32(this + 0x38, u32::from(c.word(1) != 0));
        e.register(OBJ_SLOT_BASE + 4, |_, _| 0x33u32.into_ret());
        e.register(OBJ_SLOT_BASE + 0xb4, |_, _| 0x4444u32.into_ret());
        vec![
            this,
            if c.word(0) != 0 { 0x1234 } else { 0 },
            2,
            3,
            4,
            5,
            6,
            7,
            8,
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_1420,
        rsg::d3d_shader_set_declaration(Ptr, u32)
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_sys(e);
        let old = e.mem.alloc(8);
        e.mem.set_u32(old, OBJ_VT);
        e.mem.set_u32(old + 4, 1);
        let new = e.mem.alloc(8);
        e.mem.set_u32(new, OBJ_VT);
        e.mem.set_u32(new + 4, 1);
        let this = e.mem.alloc(0x40);
        if c.word(0) != 0 {
            e.mem.set_u32(this + 0x28, old);
        }
        vec![this, if c.word(1) != 0 { new } else { 0 }]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_1470,
        rsg::d3d_shader_destroy_renderer_data(Ptr)
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_sys(e);
        if c.word(0) != 0 {
            let pass = e.mem.alloc(0x68);
            let s = e.mem.alloc(8);
            e.mem.set_u32(s, OBJ_VT);
            e.mem.set_u32(pass + 0x44, s);
            e.mem.set_u32(pass + 0x5c, s);
            e.mem.set_u32(0x0126_f74c, pass);
        }
        let this = e.mem.alloc(0x40);
        e.mem.set_u8(this + 0x10, 1);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_14b0,
        rsg::d3d_shader_recreate_renderer_data(Ptr)
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_sys(e);
        if c.word(1) != 0 {
            let pass = e.mem.alloc(0x68);
            let s = e.mem.alloc(8);
            e.mem.set_u32(s, OBJ_VT);
            e.mem.set_u32(pass + 0x44, s);
            e.mem.set_u32(pass + 0x5c, s);
            e.mem.set_u32(0x0126_f74c, pass);
        }
        let this = e.mem.alloc(0x40);
        if c.word(0) != 0 {
            e.mem.set_u32(this + 0x18, 0x7777);
        }
        vec![this]
    })
    .run()
    .assert_same();

    let configure = |diff: Diff| {
        diff.family(&SHADER).inputs(&[Input::Flag]).setup(|e, c| {
            setup_sys(e);
            let pass = e.mem.alloc(0x68);
            if c.word(0) != 0 {
                e.mem.set_u32(pass + 0x44, 0x1111);
                e.mem.set_u32(pass + 0x5c, 0x2222);
            }
            e.mem.set_u32(0x0126_f74c, pass);
            vec![0]
        })
    };
    Diff::new(entry!(0x00e8_14f0, rsg::d3d_shader_has_pixel_shader(Ptr) -> u32))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e8_1500, rsg::d3d_shader_has_vertex_shader(Ptr) -> u32))
        .with(configure)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e8_1510,
        rsg::d3d_shader_rebuild_constant_extra_data(Ptr, u32)
    ))
    .family(&SHADER)
    .goes_by_address(&[
        REMOVE_EXTRA_DATA,
        NI_NEW,
        SCM_EXTRA_CONSTRUCT,
        GET_EXTRA_DATA,
        ADD_EXTRA_UNNAMED,
    ])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_sys(e);
        let mode = c.word(0);
        let map = e.mem.alloc(0x20);
        e.mem.set_u32(map, OBJ_VT);
        e.mem.set_u16(map + 0x18, if mode == 0 { 0 } else { 2 });
        let ent = e.mem.alloc(0x20);
        e.mem.set_u32(ent + 0x14, 0x3000_0001);
        e.mem.set_u32(ent + 0x1c, 0x1234);
        e.register_double(OBJ_SLOT_BASE + 0x74, move |_, a| {
            (if a[1] == 0 { ent } else { 0 }).into_ret()
        });
        let arr0 = e.mem.alloc(0x40);
        let arr1 = e.mem.alloc(0x40);
        e.register_double(SCM_EXTRA_CONSTRUCT, move |e, a| {
            let ex = a[0];
            e.mem.set_u32(ex + 0x18, 0);
            e.mem.set_u32(ex + 0x20, 0);
            e.mem.set_u32(ex + 0x24, arr0);
            e.mem.set_u32(ex + 0x2c, arr1);
            ex.into_ret()
        });
        e.register_double(GET_EXTRA_DATA, move |_, _| {
            (if mode == 2 { 0xbeef } else { 0 }).into_ret()
        });
        let pass = e.mem.alloc(0x68);
        e.mem.set_u32(pass + 0x34, map);
        e.mem.set_u32(pass + 0x48, map);
        e.mem.set_u32(0x0126_f74c, pass);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x30, map);
        e.mem.set_u32(this + 0x34, map);
        vec![this, 0x8000]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_1880,
        rsg::d3d_shader_setup_geometry(Ptr, u32) -> bool
    ))
    .family(&SHADER)
    .goes_by_address(&[REMOVE_EXTRA_DATA])
    .setup(|e, _| {
        setup_sys(e);
        let this = e.mem.alloc(0x40);
        vec![this, 0x8000]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_18a0,
        rsg::shader_interface_construct(Ptr) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_SHADER_CONSTRUCT])
    .setup(|e, _| {
        setup_sys(e);
        let this = e.mem.alloc(0x24);
        e.mem.write(this, &[0xcc; 0x24]);
        vec![this]
    })
    .run()
    .assert_same();
}
