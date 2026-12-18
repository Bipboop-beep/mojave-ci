//! Differential tests for `d3d_index_buffers` (12) and `d3d_dx9_textures` (26)
//! (`gamebryo-063`, 38 functions).

use super::d3d_shaders_core::{setup_base, OBJ_VT, VT_BASE};
use super::ROUNDING_BY_THREAD;
use engine_core::entry;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::{d3d_dx9_textures, d3d_index_buffers, SHADER};

const BY_ADDR: &[u32] = &[
    0x0040_1050,
    0x0040_fbf0,
    0x0043_a010,
    0x004d_cbe0,
    0x0065_3290,
    0x00a2_9680,
    0x00a4_63e0,
    0x00a5_3c30,
    0x00a5_b690,
    0x00a5_b950,
    0x00a5_bca0,
    0x00a5_bdd0,
    0x00a5_be90,
    0x00a5_c240,
    0x00a5_d3a0,
    0x00a5_d3d0,
    0x00a6_2a10,
    0x00a6_6960,
    0x00a6_9d80,
    0x00a7_6640,
    0x00a7_7980,
    0x00a7_cca0,
    0x00a8_f3e0,
    0x00a8_f3f0,
    0x00a8_f440,
    0x00a9_0180,
    0x00a9_2960,
    0x00a9_8110,
    0x00a9_8170,
    0x00a9_81d0,
    0x00a9_84b0,
    0x00a9_8740,
    0x00a9_be80,
    0x00aa_1070,
    0x00aa_10f0,
    0x00aa_13e0,
    0x00aa_1420,
    0x00aa_1460,
    0x00aa_1490,
    0x00aa_2080,
    0x00aa_4060,
    0x00b5_7ea0,
    0x00b5_7f20,
    0x00b6_01a0,
    0x00b7_1300,
    0x00b7_9950,
    0x00ba_3aa0,
    0x00c0_6ee0,
    0x00c0_6f30,
    0x00c1_d790,
    0x00e6_8760,
    0x00e6_87a0,
    0x00e6_8830,
    0x00e6_fe30,
    0x00e7_d250,
    0x00e7_d390,
    0x00e7_dd50,
    0x00e7_ddf0,
    0x00e7_eb00,
    0x00e7_ec00,
    0x00e7_ec90,
    0x00e7_ecd0,
    0x00e8_0570,
    0x00e8_0580,
    0x00e8_0590,
    0x00e8_05b0,
    0x00e8_05f0,
    0x00e8_0630,
    0x00e8_12f0,
    0x00e8_90c0,
    0x00e8_bfa0,
    0x00e8_bff0,
    0x00ec_44d0,
    0x00ec_5fce,
    0x00ec_61c0,
    0x00ec_658f,
    0x00ec_7f1e,
    0x00ec_8d5f,
    0x00ec_adb8,
    0x00ee_88b0,
    0x00ee_88d0,
    0x00ee_8910,
    0x00ee_89f0,
    0x00ee_8a10,
];

const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_DELETE: u32 = 0x00aa_1460;
const MEM_FREE: u32 = 0x00aa_4060;
const REPORT_EMPTY: u32 = 0x00a2_9680;
const MAP_LOOKUP: u32 = 0x00a5_3c30;
const MAP_SET: u32 = 0x00b5_7ea0;
const MAP_ITERATE: u32 = 0x00b5_7f20;
const MAP_REMOVE_ALL: u32 = 0x00b6_01a0;
const MEMCPY: u32 = 0x00ec_44d0;
const MEMSET: u32 = 0x00ec_61c0;
const RAND: u32 = 0x00ec_adb8;

const NI_OBJECT_CONSTRUCT: u32 = 0x00a5_d3a0;
const NI_OBJECT_DESTRUCT: u32 = 0x00a5_d3d0;
const PIXEL_FORMAT_DEFAULT: u32 = 0x00a7_cca0;
const MAKE_TEX_BUF_DATA: u32 = 0x00e7_d250;
const MAKE_CUBE_FACE: u32 = 0x00e7_d390;
const NI_SHADER_CONSTRUCT: u32 = 0x00a8_f440;
const FIXED_STRING_MAKE: u32 = 0x00a5_b690;
const SET_NAME: u32 = 0x00a5_b950;
const MAKE_PASS: u32 = 0x00e8_04d0;
const SHADER_RENDER_BASE: u32 = 0x00a8_f3e0;
const SET_SAMPLER_STATE_LEAF: u32 = 0x00e8_90c0;
const RELEASE_GROUP: u32 = 0x00e7_ecd0;
const SHADER_IFACE_INIT: u32 = 0x00e8_0570;
const SOURCE_CAST: u32 = 0x0065_3290;
const PERSISTENT_CONSTRUCT: u32 = 0x00a9_81d0;
const RENDERER_RELEASE_SHADER: u32 = 0x00e7_5310;
const NI_SHADER_DESTRUCT: u32 = 0x00a8_f3a0;

const SLOT_BASE_DEV: u32 = 0x00f8_2000;
const SLOT_BASE_IB: u32 = 0x00f8_3000;
const SLOT_BASE_TEX: u32 = 0x00f8_4000;
const SLOT_BASE_REND: u32 = 0x00f8_5000;

fn make_vtable(e: &mut Engine, vt: u32, fn_base: u32, slots: u32) {
    e.map(vt & !0xfff, 0x1000);
    for i in 0..slots {
        let off = i * 4;
        e.mem.set_u32(vt + off, fn_base + off);
        e.register(fn_base + off, |_, _| Ret::default());
    }
}

fn setup_common(e: &mut Engine) {
    setup_base(e);
    e.map(0x0101_2000, 0x1000);
    e.map(0x0101_f000, 0x1000);
    e.map(0x0102_9000, 0x1000);
    e.map(0x0102_d000, 0x1000);
    e.map(0x0109_b000, 0x1000);
    e.map(0x0109_e000, 0x1000);
    e.map(0x010e_e000, 0x1000);
    e.map(0x010f_0000, 0x1000);
    e.map(0x011f_4000, 0x1000);
    e.map(0x0126_f000, 0x1000);
    e.set_global(0x0101_2070, 1.0f64);
    e.set_global(0x0101_ffa0, 0.1f64);
    e.set_global(0x0102_9790, 32767.0f64);
    e.set_global(0x0102_dfe0, 127.0f64);
    e.set_global(0x0109_ed88, -32767.0f64);
    let empty_name = e.mem.alloc(0x10);
    e.mem.set_u32(0x0109_b220, empty_name + 8);
    for addr in [
        NI_FREE,
        NI_DELETE,
        MEM_FREE,
        REPORT_EMPTY,
        MAP_SET,
        MAP_REMOVE_ALL,
        NI_OBJECT_DESTRUCT,
        PIXEL_FORMAT_DEFAULT,
        SET_NAME,
        SHADER_RENDER_BASE,
        SET_SAMPLER_STATE_LEAF,
        RELEASE_GROUP,
        PERSISTENT_CONSTRUCT,
        RENDERER_RELEASE_SHADER,
        NI_SHADER_DESTRUCT,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(NI_SHADER_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(NI_OBJECT_CONSTRUCT, |_, a| a[0].into_ret());
    super::setup_rsg_pools(e);
    e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    e.register(MEMSET, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1].to_le_bytes()[0]);
        }
        a[0].into_ret()
    });
    e.register(MEMCPY, |e, a| {
        for i in 0..a[2] {
            let b = e.mem.u8(a[1] + i);
            e.mem.set_u8(a[0] + i, b);
        }
        a[0].into_ret()
    });
}

fn setup_ib_rig(
    e: &mut Engine,
    create_hr: u32,
    desc_hr: u32,
    lock_hr: u32,
    desc: [u32; 5],
) -> (u32, u32, u32, u32) {
    setup_common(e);
    let dev_vt = 0x010e_5000;
    let ib_vt = 0x010e_6000;
    make_vtable(e, dev_vt, SLOT_BASE_DEV, 0x80);
    make_vtable(e, ib_vt, SLOT_BASE_IB, 0x20);
    let ib = e.mem.alloc(0x10);
    e.mem.set_u32(ib, ib_vt);
    let locked_mem = e.mem.alloc(0x100);
    e.register_double(SLOT_BASE_DEV + 0x6c, move |e, a| {
        if create_hr == 0 {
            e.mem.set_u32(a[5], ib);
        }
        create_hr.into_ret()
    });
    e.register_double(SLOT_BASE_IB + 0x34, move |e, a| {
        for (i, &w) in desc.iter().enumerate() {
            e.mem.set_u32(a[1] + (i as u32) * 4, w);
        }
        desc_hr.into_ret()
    });
    e.register_double(SLOT_BASE_IB + 0x2c, move |e, a| {
        e.mem.set_u32(a[3], locked_mem);
        lock_hr.into_ret()
    });
    let dev = e.mem.alloc(0x10);
    e.mem.set_u32(dev, dev_vt);
    let mgr = e.mem.alloc(0x4c);
    e.mem.set_u32(mgr + 8, dev);
    (mgr, dev, ib, locked_mem)
}

#[test]
fn index_buffer_create_and_pack() {
    Diff::new(entry!(
        0x00e8_f190,
        d3d_index_buffers::create_index_buffer(Ptr, u32, u32, u32, u32, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        let create_hr = if c.word(0) == 0 { 0 } else { 0x8876_086c };
        let (mgr, _, _, _) = setup_ib_rig(e, create_hr, 0, 0, [0x65, 7, 8, 1, 0x40]);
        let desc = if c.word(1) == 0 { 0 } else { e.mem.alloc(0x14) };
        vec![mgr, 0x40, 8, 0x65, 1, desc]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_f200,
        d3d_index_buffers::pack_buffer(Ptr, u32, u32, u32, u32, Ptr, u32, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        let mode = c.word(0);
        let create_hr = if mode == 3 { 0x8876_086c } else { 0 };
        let desc_hr = if mode == 2 { 0x8000_4005 } else { 0 };
        let lock_hr = if mode == 4 { 0x8876_0868 } else { 0 };
        let desc = if mode == 5 {
            [0x65, 7, 8, 1, 0x04]
        } else {
            [0x65, 7, 8, 1, 0x40]
        };
        let (mgr, _, ib, _) = setup_ib_rig(e, create_hr, desc_hr, lock_hr, desc);
        if mode == 0 {
            e.mem.set_u32(mgr + 8, 0);
        }
        let indices = e.mem.alloc(0x20);
        for i in 0..8u32 {
            e.mem.set_u16(indices + i * 2, (i as u16) + 3);
        }
        let length_out = e.mem.alloc(4);
        let idx_arg = if mode == 1 { 0 } else { indices };
        let count = if mode == 6 { 0 } else { 4 };
        let reuse = if mode == 2 || mode == 5 || mode == 6 {
            ib
        } else {
            0
        };
        vec![mgr, idx_arg, count, 8, reuse, length_out, 1, 8]
    })
    .run()
    .assert_same();
}

#[test]
fn index_buffer_point_and_line_connectivity() {
    Diff::new(entry!(
        0x00e8_f360,
        d3d_index_buffers::resize_temp_point_connectivity(Ptr, u32, u32, u8, u32, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        let mode = c.word(0);
        let create_hr = if mode == 4 { 0x8876_086c } else { 0 };
        let desc_hr = if mode == 3 { 0x8000_4005 } else { 0 };
        let lock_hr = if mode == 5 { 0x8876_0868 } else { 0 };
        let desc = if mode == 6 {
            [0x65, 7, 8, 1, 4]
        } else {
            [0x65, 7, 8, 1, 0x60]
        };
        let (mgr, _, ib, _) = setup_ib_rig(e, create_hr, desc_hr, lock_hr, desc);
        if mode == 0 {
            e.mem.set_u32(mgr + 8, 0);
        }
        if matches!(mode, 1 | 2 | 3 | 6) {
            e.mem.set_u32(mgr + 0xc, ib);
        }
        let refill = u32::from(mode == 2);
        vec![mgr, 3, 4, refill, 8, 1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_f520,
        d3d_index_buffers::resize_temp_line_connectivity(Ptr, u32, u32, Ptr, u32, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        let mode = c.word(0);
        let create_hr = if mode == 3 { 0x8876_086c } else { 0 };
        let lock_hr = if mode == 4 { 0x8876_0868 } else { 0 };
        let (mgr, _, ib, _) = setup_ib_rig(e, create_hr, 0, lock_hr, [0x65, 7, 8, 1, 0x40]);
        if mode == 1 {
            e.mem.set_u32(mgr + 0x14, ib);
        }
        let flags = e.mem.alloc(8);
        for (i, &b) in [1u8, 0, 1, 1].iter().enumerate() {
            e.mem.set_u8(flags + i as u32, b);
        }
        let indices_out = e.mem.alloc(4);
        let flags_arg = if mode == 0 { 0 } else { flags };
        let count = if mode == 5 { 0 } else { 4 };
        vec![mgr, count, flags_arg, indices_out, 8, 1]
    })
    .run()
    .assert_same();
}

#[test]
fn index_buffer_manager_lifecycle_and_maps() {
    Diff::new(entry!(
        0x00e8_fb20,
        d3d_index_buffers::construct(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        let (mgr, dev, _, _) = setup_ib_rig(e, 0, 0, 0, [0; 5]);
        vec![mgr, dev]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_f6d0,
        d3d_index_buffers::destroy_default_buffers(Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let (mgr, _, ib, _) = setup_ib_rig(e, 0, 0, 0, [0; 5]);
        let buckets = e.mem.alloc(8);
        e.mem.set_u32(mgr + 0x20, 2);
        e.mem.set_u32(mgr + 0x24, buckets);
        let record = e.mem.alloc(0x1c);
        let entry = e.mem.alloc(0x38);
        e.mem.set_u32(entry + 0x20, ib);
        e.mem.set_u32(record + 0xc, entry);
        let item = e.mem.alloc(0xc);
        if c.word(0) != 0 {
            e.mem.set_u32(buckets + 4, item);
            e.mem.set_u32(mgr + 0xc, ib);
            e.mem.set_u32(mgr + 0x14, ib);
        }
        e.register_double(MAP_ITERATE, move |e, a| {
            e.mem.set_u32(a[1], 0);
            e.mem.set_u32(a[3], record);
            Ret::default()
        });
        vec![mgr]
    })
    .run()
    .assert_same();

    for &(addr, func) in &[
        (
            0x00e8_f7c0u32,
            d3d_index_buffers::ib_map_base_deleting_destructor as fn(&mut Engine, Ptr, u32) -> Ptr,
        ),
        (0x00e8_f800, d3d_index_buffers::ib_map_deleting_destructor),
    ] {
        Diff::new(entry!(addr, func(Ptr, u32) -> Ptr))
            .family(&SHADER)
            .goes_by_address(BY_ADDR)
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                setup_common(e);
                let map = e.mem.alloc(0x10);
                let buckets = e.mem.alloc(8);
                e.mem.set_u32(map + 8, buckets);
                vec![map, c.word(0)]
            })
            .run()
            .assert_same();
    }

    let build_mgr_for_destroy = |e: &mut Engine| {
        let (mgr, _, ib, _) = setup_ib_rig(e, 0, 0, 0, [0; 5]);
        let map_vt = 0x010e_7000;
        make_vtable(e, map_vt, 0x00f8_6000, 4);
        e.register(0x00f8_6004, |_, a| a[1].into_ret());
        for off in [0x1cu32, 0x2c, 0x3c] {
            let buckets = e.mem.alloc(8);
            e.mem.set_u32(mgr + off, map_vt);
            e.mem.set_u32(mgr + off + 4, 2);
            e.mem.set_u32(mgr + off + 8, buckets);
        }
        let buckets = e.mem.u32(mgr + 0x2c + 8);
        let info = e.mem.alloc(0x1c);
        let entry = e.mem.alloc(0x38);
        e.mem.set_u32(entry + 0x20, ib);
        e.mem.set_u32(info + 0x10, entry);
        let item0 = e.mem.alloc(0xc);
        let item1 = e.mem.alloc(0xc);
        e.mem.set_u32(item0 + 8, info);
        e.mem.set_u32(item1 + 4, 1);
        e.mem.set_u32(buckets, item0);
        e.mem.set_u32(buckets + 4, item1);
        e.mem.set_u32(mgr + 0xc, ib);
        e.mem.set_u32(mgr + 0x14, ib);
        mgr
    };

    Diff::new(entry!(0x00e8_f840, d3d_index_buffers::destruct(Ptr)))
        .family(&SHADER)
        .goes_by_address(BY_ADDR)
        .inputs(&[Input::Of(&[0])])
        .setup(move |e, _| vec![build_mgr_for_destroy(e)])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e8_fc30,
        d3d_index_buffers::deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(move |e, c| vec![build_mgr_for_destroy(e), c.word(0)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_fa80,
        d3d_index_buffers::find_or_create_ib_info(Ptr, u32, u32, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_common(e);
        let existing = e.mem.alloc(0x1c);
        let hit = c.word(1);
        e.register_double(MAP_LOOKUP, move |e, a| {
            if hit != 0 {
                e.mem.set_u32(a[2], existing);
                1u32.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        let mgr = e.mem.alloc(0x4c);
        vec![mgr, 8, 0x65, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_fc50,
        d3d_index_buffers::get_index_buffer(Ptr, u32, u32, u32, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let (mgr, _, ib, _) = setup_ib_rig(e, 0, 0, 0, [0x65, 7, 8, 1, 0x40]);
        let info = e.mem.alloc(0x1c);
        let entry = e.mem.alloc(0x38);
        e.mem.set_u32(entry + 0x20, ib);
        if mode == 0 {
            e.mem.set_u32(mgr + 8, 0);
        } else if mode == 2 {
            e.mem.set_u32(entry + 0x14, 0x20);
            e.mem.set_u32(info + 8, entry);
        } else if mode == 3 {
            e.mem.set_u8(info + 4, 4);
            e.mem.set_u32(entry + 0x14, 0x80);
            e.mem.set_u32(info + 0x18, entry);
        }
        let found_info = if mode == 4 { 0 } else { info };
        e.register_double(MAP_LOOKUP, move |e, a| {
            if found_info != 0 {
                e.mem.set_u32(a[2], found_info);
                1u32.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        let pool = if mode == 4 { 3 } else { 0 };
        vec![mgr, 0x40, 8, 0x65, pool]
    })
    .run()
    .assert_same();
}

fn setup_texture_rig(e: &mut Engine, tex_hr: u32, cube_hr: u32) -> (u32, u32, u32, u32, u32) {
    setup_common(e);
    let dev_vt = 0x010e_5000;
    let tex_vt = 0x010e_6000;
    let rend_vt = 0x010e_7000;
    make_vtable(e, dev_vt, SLOT_BASE_DEV, 0x80);
    make_vtable(e, tex_vt, SLOT_BASE_TEX, 0x40);
    make_vtable(e, rend_vt, SLOT_BASE_REND, 0x70);
    let dev = e.mem.alloc(0x10);
    e.mem.set_u32(dev, dev_vt);
    let rend = e.mem.alloc(0x900);
    e.mem.set_u32(rend, rend_vt);
    e.mem.set_u32(rend + 0x288, dev);
    let fmt = e.mem.alloc(0x44);
    e.mem.set_u32(fmt + 0xc, 0x15);
    e.mem.set_u8(fmt + 1, 32);
    for table in [0x700u32, 0x758, 0x808] {
        e.mem.set_u32(rend + table + 0x18, fmt);
    }
    e.register(SLOT_BASE_TEX + 0x94, |_, _| 64u32.into_ret());
    e.register(SLOT_BASE_TEX + 0x98, |_, _| 32u32.into_ret());
    e.register(SLOT_BASE_TEX + 0xa4, |_, _| 0x4444u32.into_ret());
    let created_tex = e.mem.alloc(0x10);
    e.mem.set_u32(created_tex, OBJ_VT);
    e.register_double(SLOT_BASE_DEV + 0x5c, move |e, a| {
        e.mem.set_u32(a[7], created_tex);
        tex_hr.into_ret()
    });
    e.register_double(SLOT_BASE_DEV + 0x64, move |e, a| {
        e.mem.set_u32(a[6], created_tex);
        cube_hr.into_ret()
    });
    let tex = e.mem.alloc(0x80);
    e.mem.set_u32(tex, tex_vt);
    e.mem.set_u32(tex + 0x18, 0);
    e.mem.set_u32(tex + 0x1c, 0);
    e.mem.set_u32(tex + 0x20, 1);
    for f in 0..6u32 {
        e.mem.set_u32(tex + 0x4c + 4 * f, 0x200 + f);
    }
    (rend, dev, tex, fmt, created_tex)
}

#[test]
fn rendered_and_cube_texture_data() {
    Diff::new(entry!(
        0x00e8_fd60,
        d3d_dx9_textures::rendered_texture_data_construct(Ptr, u32, u32, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        let (rend, _, tex, _, _) = setup_texture_rig(e, 0, 0);
        let this = e.mem.alloc(0x70);
        vec![this, tex, rend, 0x99]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_fd80,
        d3d_dx9_textures::rendered_texture_data_destruct(Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let (rend, _, tex, _, surf) = setup_texture_rig(e, 0, 0);
        let this = e.mem.alloc(0x70);
        e.mem.set_u32(this + 8, tex);
        e.mem.set_u32(this + 0x60, rend);
        e.mem
            .set_u32(this + 0x6c, if c.word(0) != 0 { surf } else { 0 });
        vec![this]
    })
    .run()
    .assert_same();

    for &(addr, func) in &[
        (
            0x00e8_fdc0u32,
            d3d_dx9_textures::rendered_texture_data_deleting_destructor
                as fn(&mut Engine, Ptr, u32) -> Ptr,
        ),
        (
            0x00e9_0080,
            d3d_dx9_textures::rendered_cube_map_data_deleting_destructor,
        ),
    ] {
        Diff::new(entry!(addr, func(Ptr, u32) -> Ptr))
            .family(&SHADER)
            .goes_by_address(BY_ADDR)
            .inputs(&[Input::Of(&[0, 1]), Input::Of(&[0, 1])])
            .setup(|e, c| {
                let (rend, _, tex, _, surf) = setup_texture_rig(e, 0, 0);
                let this = e.mem.alloc(0x70);
                e.mem.set_u32(this + 8, tex);
                e.mem.set_u32(this + 0x60, rend);
                e.mem
                    .set_u32(this + 0x6c, if c.word(1) != 0 { surf } else { 0 });
                vec![this, c.word(0)]
            })
            .run()
            .assert_same();
    }

    Diff::new(entry!(
        0x00e8_fe10,
        d3d_dx9_textures::rendered_texture_data_create_surf(Ptr, u32, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let tex_hr = if mode == 4 { 0x8876_0868 } else { 0 };
        let (rend, _, tex, _, _) = setup_texture_rig(e, tex_hr, 0);
        let this = e.mem.alloc(0x70);
        e.mem.set_u32(this + 0x60, rend);
        if mode == 2 {
            e.mem.set_u8(tex + 0x40, 1);
            e.mem.set_u8(tex + 0x41, 1);
            e.mem.set_u32(tex + 0x44, 0x33);
        } else if mode == 3 {
            e.mem.set_u8(0x0126_f0d0, 1);
        }
        let tex_arg = if mode == 0 { 0 } else { tex };
        let kind = if mode == 2 { 2 } else { 0 };
        vec![this, tex_arg, kind]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_ff60,
        d3d_dx9_textures::rendered_texture_data_create(u32, u32, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let mode = c.word(0);
        let (rend, _, tex, _, d3d_tex) = setup_texture_rig(e, 0, 0);
        let queried = e.mem.alloc(8);
        e.mem.set_u32(queried, OBJ_VT);
        let qi_hr = if mode == 2 { 0x8000_4002 } else { 0 };
        let d3d_vt = 0x010e_8000;
        make_vtable(e, d3d_vt, 0x00f8_7000, 8);
        e.mem.set_u32(d3d_tex, d3d_vt);
        e.register_double(0x00f8_7000, move |e, a| {
            e.mem.set_u32(a[2], queried);
            qi_hr.into_ret()
        });
        e.mem.set_u32(0x010f_02fc, VT_BASE);
        e.mem.set_u32(0x010f_02fc + 0x9c, 0x00f8_7020);
        e.register_double(0x00f8_7020, move |_, _| d3d_tex.into_ret());
        let buf_ret = if mode == 3 { 0u32 } else { 0x5555 };
        e.register_double(MAKE_TEX_BUF_DATA, move |_, _| buf_ret.into_ret());
        let tex_arg = if mode == 0 { 0 } else { tex };
        vec![tex_arg, rend, 1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_00c0,
        d3d_dx9_textures::rendered_cube_map_data_create_surf(Ptr, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let mode = c.word(0);
        let cube_hr = if mode == 3 { 0x8876_0868 } else { 0 };
        let (rend, _, tex, _, _) = setup_texture_rig(e, 0, cube_hr);
        let this = e.mem.alloc(0x70);
        e.mem.set_u32(this + 0x60, rend);
        if mode == 2 {
            e.mem.set_u8(tex + 0x41, 1);
            e.mem.set_u32(tex + 0x44, 0x33);
        }
        vec![this, if mode == 0 { 0 } else { tex }]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_01a0,
        d3d_dx9_textures::rendered_cube_map_data_create(u32, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let mode = c.word(0);
        let (rend, _, tex, _, d3d_tex) = setup_texture_rig(e, 0, 0);
        e.mem.set_u32(0x010f_049c, VT_BASE);
        e.mem.set_u32(0x010f_049c + 0x9c, 0x00f8_7030);
        e.register_double(0x00f8_7030, move |_, _| d3d_tex.into_ret());
        e.register_double(MAKE_CUBE_FACE, move |_, a| {
            if mode == 2 && a[1] == 2 {
                0u32.into_ret()
            } else {
                (0x6000 + a[1]).into_ret()
            }
        });
        vec![if mode == 0 { 0 } else { tex }, rend]
    })
    .run()
    .assert_same();
}

#[test]
fn dynamic_texture_data_and_persistent_loader() {
    Diff::new(entry!(
        0x00e9_02d0,
        d3d_dx9_textures::dynamic_texture_data_get_surface(Ptr) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 0x1234_5678])])
    .setup(|e, c| {
        let this = e.mem.alloc(0x74);
        e.mem.set_u32(this + 0x6c, c.word(0));
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_02e0,
        d3d_dx9_textures::dynamic_texture_data_get_flag(Ptr) -> u8
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1, 0x7f])])
    .setup(|e, c| {
        let this = e.mem.alloc(0x74);
        e.mem.set_u8(this + 0x70, c.word(0) as u8);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_02f0,
        d3d_dx9_textures::dynamic_texture_data_set_flag(Ptr, u8)
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1, 0xff])])
    .setup(|e, c| {
        let this = e.mem.alloc(0x74);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_0300,
        d3d_dx9_textures::dynamic_texture_data_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let (rend, _, tex, _, _) = setup_texture_rig(e, 0, 0);
        let this = e.mem.alloc(0x74);
        e.mem.set_u32(this + 8, tex);
        e.mem.set_u32(this + 0x60, rend);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_0340,
        d3d_dx9_textures::dynamic_texture_data_create_surf(Ptr, u32, u8) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        let mode = c.word(0);
        let (rend, _, tex, _, created) = setup_texture_rig(e, 0, 0);
        let calls_slot = e.mem.alloc(4);
        e.register_double(SLOT_BASE_DEV + 0x5c, move |e, a| {
            let n = e.mem.u32(calls_slot) + 1;
            e.mem.set_u32(calls_slot, n);
            if (mode == 3 && n == 1) || (mode == 4 && n == 2) {
                return 0x8876_0868u32.into_ret();
            }
            e.mem.set_u32(a[7], created);
            0u32.into_ret()
        });
        let this = e.mem.alloc(0x74);
        e.mem.set_u32(this + 0x60, rend);
        let tex_arg = if mode == 0 { 0 } else { tex };
        let dynamic = u32::from(mode == 1);
        vec![this, tex_arg, dynamic]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_04c0,
        d3d_dx9_textures::dynamic_texture_data_create(u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let mode = c.word(0);
        let tex_hr = if mode == 2 { 0x8876_0868 } else { 0 };
        let (rend, _, tex, _, _) = setup_texture_rig(e, tex_hr, 0);
        e.mem.set_u32(0x011f_4748, rend);
        e.mem.set_u8(rend + 0x6f5, 1);
        e.mem.set_u32(0x010f_05ec, VT_BASE);
        if mode == 0 {
            e.mem.set_u8(tex + 0x38, 1);
        }
        vec![tex]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_16d0,
        d3d_dx9_textures::persistent_src_texture_renderer_data_create_object() -> u32
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_common(e);
        if c.word(0) == 0 {
            e.register(NI_NEW, |_, _| 0u32.into_ret());
        }
        vec![]
    })
    .run()
    .assert_same();
}

#[test]
fn error_shader_and_texture_manager() {
    Diff::new(entry!(
        0x00e9_0550,
        d3d_dx9_textures::error_shader_get_rtti(Ptr) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| vec![e.mem.alloc(0x40)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_0560,
        d3d_dx9_textures::error_shader_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_common(e);
        let empty = e.mem.u32(0x0109_b220);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 8, empty);
        e.mem.set_u32(0x0126_f74c, 0x1234);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_0590,
        d3d_dx9_textures::error_shader_pre_process_pipeline(
            Ptr, u32, u32, u32, u32, u32, u32, u32
        ) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_common(e);
        let mode = c.word(0);
        let step = e.mem.alloc(4);
        e.register_double(RAND, move |e, _| {
            let n = e.mem.u32(step);
            e.mem.set_u32(step, n + 1);
            let vals = [0u32, 16383, 32767, 12345, 29111];
            vals[((n + mode) as usize) % vals.len()].into_ret()
        });
        let group = e.mem.alloc(0x14);
        let holder = e.mem.alloc(0x40);
        if mode == 1 {
            e.mem.set_u32(holder + 0x30, group);
        }
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x3c, holder);
        vec![this, 1, 2, 3, 4, 5, 6, 7]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_0760,
        d3d_dx9_textures::error_shader_setup_transformations(
            Ptr, u32, u32, u32, u32, u32, u32, u32, u32
        ) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_common(e);
        let mode = c.word(0);
        let step = e.mem.alloc(4);
        e.register_double(RAND, move |e, _| {
            let n = e.mem.u32(step);
            e.mem.set_u32(step, n + 1);
            let vals = [777u32, 16384, 32761];
            vals[((n + mode) as usize) % vals.len()].into_ret()
        });
        let rend = e.mem.alloc(0x300);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x18, rend);
        e.mem.set_u32(this + 0x38, 1);
        let transform = e.mem.alloc(0x34);
        e.mem.set_u32(transform + 0x24, 1.25f32.to_bits());
        e.mem.set_u32(transform + 0x28, (-2.5f32).to_bits());
        e.mem.set_u32(transform + 0x2c, 3.75f32.to_bits());
        let bound = e.mem.alloc(0x10);
        e.mem.set_u32(
            bound + 0xc,
            if mode == 0 {
                10.0f32.to_bits()
            } else {
                13.37f32.to_bits()
            },
        );
        vec![this, 1, 2, 3, 4, 5, 6, transform, bound]
    })
    .run()
    .assert_same();

    let setup_stage_and_pass = |e: &mut Engine, drop_to_zero: bool| -> u32 {
        setup_common(e);
        let stage_cache = e.mem.alloc(0xb8);
        let stage = e.mem.alloc(0x68);
        e.mem.set_u32(stage + 0x10, stage_cache);
        e.mem
            .set_u32(stage + 0x60, if drop_to_zero { 0 } else { 2 });
        let stage_elems = e.mem.alloc(8);
        e.mem.set_u32(stage_elems, stage);
        let stage_pool = e.mem.alloc(0x20);
        e.mem.set_u32(stage_pool, stage_elems);
        e.mem.set_u32(stage_pool + 8, 1);
        e.mem.set_u32(0x0126_f6cc, stage_pool);
        let pass_elems = e.mem.alloc(8);
        let pass_pool = e.mem.alloc(0x20);
        e.mem.set_u32(pass_pool, pass_elems);
        e.mem.set_u32(pass_pool + 4, 2);
        e.mem.set_u32(0x0126_f72c, pass_pool);
        let pass = e.mem.alloc(0x68);
        let stages_arr = e.mem.alloc(0x20);
        e.mem.set_u32(pass + 0x10, 4);
        e.mem.set_u32(pass + 0x14, 0);
        e.mem.set_u32(pass + 0x1c, stages_arr);
        e.mem.set_u32(pass + 0x64, if drop_to_zero { 1 } else { 3 });
        e.register_double(MAKE_PASS, move |e, a| {
            e.mem.set_u32(a[0], pass);
            Ret::default()
        });
        let this = e.mem.alloc(0x40);
        this
    };

    Diff::new(entry!(
        0x00e9_0850,
        d3d_dx9_textures::error_shader_create_stages_and_passes(Ptr) -> u8
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(move |e, c| vec![setup_stage_and_pass(e, c.word(0) != 0)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_09e0,
        d3d_dx9_textures::error_shader_construct(Ptr) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(move |e, c| {
        let this = setup_stage_and_pass(e, false);
        let empty = e.mem.u32(0x0109_b220);
        let handle = if c.word(0) == 0 {
            empty
        } else {
            let buf = e.mem.alloc(0x20);
            e.mem.set_u32(buf, 2);
            buf + 8
        };
        e.register_double(FIXED_STRING_MAKE, move |_, _| handle.into_ret());
        vec![this]
    })
    .run()
    .assert_same();

    let setup_decl_shader = |e: &mut Engine| -> u32 {
        setup_common(e);
        make_vtable(e, 0x010e_e70c, 0x00f8_8000, 0x30);
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let rend = e.mem.alloc(0x300);
        e.mem.set_u32(rend + 0x288, dev);
        let old = e.mem.alloc(8);
        e.mem.set_u32(old, OBJ_VT);
        e.mem.set_u32(old + 4, 1);
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x18, rend);
        e.mem.set_u32(this + 0x28, old);
        this
    };

    Diff::new(entry!(
        0x00e9_0970,
        d3d_dx9_textures::error_shader_create_declaration(Ptr) -> u8
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0])])
    .setup(move |e, _| vec![setup_decl_shader(e)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_0a50,
        d3d_dx9_textures::error_shader_initialize(Ptr) -> bool
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(move |e, c| {
        let this = setup_decl_shader(e);
        let mode = c.word(0);
        if mode == 2 {
            e.mem.set_u8(this + 0x10, 1);
        }
        let ok = u32::from(mode == 1);
        e.register_double(SHADER_IFACE_INIT, move |_, _| ok.into_ret());
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_0a80,
        d3d_dx9_textures::texture_manager_construct(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0])])
    .setup(|e, _| {
        let (rend, _, _, _, _) = setup_texture_rig(e, 0, 0);
        let this = e.mem.alloc(0x10);
        vec![this, rend]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_0ac0,
        d3d_dx9_textures::texture_manager_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let (_, dev, _, _, _) = setup_texture_rig(e, 0, 0);
        let this = e.mem.alloc(0x10);
        e.mem.set_u32(this + 8, dev);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_0d20,
        d3d_dx9_textures::texture_manager_get_format(Ptr, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(BY_ADDR)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let mode = c.word(0);
        let (rend, _, tex, _, _) = setup_texture_rig(e, 0, 0);
        let data = e.mem.alloc(0x30);
        e.mem.set_u32(data + 0x24, 0x33);
        let mgr = e.mem.alloc(0x10);
        e.mem.set_u32(mgr + 0xc, rend);
        if mode == 0 {
            e.mem.set_u32(tex + 0x24, data);
        }
        e.register_double(SOURCE_CAST, move |_, _| {
            if mode == 1 { 0u32 } else { 0x9000 }.into_ret()
        });
        e.register_double(SLOT_BASE_REND + 0x13c, move |e, _| {
            if mode == 2 {
                e.mem.set_u32(tex + 0x24, data);
                1u32.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        vec![mgr, tex]
    })
    .run()
    .assert_same();
}
