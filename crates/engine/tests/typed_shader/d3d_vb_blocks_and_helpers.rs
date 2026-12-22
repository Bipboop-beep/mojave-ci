//! Differential tests for `d3d_vb_blocks` (28) and `d3d_renderer_helpers` (17) —
//! 45 functions of `gamebryo-064`.

use super::d3d_shaders_core::{setup_base, OBJ_SLOT_BASE, OBJ_VT};
use super::ROUNDING_BY_THREAD;
use crate::configure::Configure;
use engine_core::entry;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::{d3d_renderer_helpers, d3d_vb_blocks, SHADER};

const MEM_ALLOC: u32 = 0x00aa_3e40;
const MEM_FREE: u32 = 0x00aa_4060;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_DELETE: u32 = 0x00aa_1460;
const MEMSET: u32 = 0x00ec_61c0;
const REGISTER_STARTUP: u32 = 0x00aa_2080;
const ALLOCATE_NODE: u32 = 0x0043_a010;
const MAP_REMOVE_ALL: u32 = 0x00b6_01a0;
const ARRAY_SET_AT: u32 = 0x00ba_3aa0;
const ARRAY_SET_SIZE: u32 = 0x00a9_0180;
const ARRAY_ADD: u32 = 0x00a6_4330;
const SPLITPATH_S: u32 = 0x00ec_7f1e;
const INIT_RELEASE_FIRST: u32 = 0x00e8_0630;
const LIST_REMOVE_ALL: u32 = 0x004e_d900;
const RENDERER_PASS_POOL_INIT: u32 = 0x00e7_ec90;
const GET_FIXED_STRING: u32 = 0x00a2_9680;
const STRING_RELEASE: u32 = 0x0040_2260;

fn setup_vb_world(e: &mut Engine) {
    setup_base(e);
    e.map(0x011c_0000, 0x1000);
    e.map(0x011c_1000, 0x1000);
    e.mem.set_u32(0x011c_0cdc, 2);
    e.mem.set_u32(0x011c_1118, 2);
    for addr in [
        MEM_FREE,
        NI_FREE,
        NI_DELETE,
        REGISTER_STARTUP,
        MAP_REMOVE_ALL,
        ARRAY_SET_AT,
        ARRAY_ADD,
        SPLITPATH_S,
        INIT_RELEASE_FIRST,
        LIST_REMOVE_ALL,
        RENDERER_PASS_POOL_INIT,
        GET_FIXED_STRING,
        STRING_RELEASE,
    ] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(MEM_ALLOC, |e, a| e.mem.alloc(a[1].max(4)).into_ret());
    e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    e.register(MEMSET, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1].to_le_bytes()[0]);
        }
        a[0].into_ret()
    });
    e.register(ALLOCATE_NODE, |e, _| e.mem.alloc(0x10).into_ret());
}

#[test]
fn material_manager_all_seven() {
    Diff::new(entry!(0x00e9_3f50, d3d_vb_blocks::set_active_renderer(u32)))
        .family(&SHADER)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            setup_vb_world(e);
            let old_dev = e.mem.alloc(8);
            e.mem.set_u32(old_dev, OBJ_VT);
            if c.word(0) != 0 {
                e.mem.set_u32(0x0126_fa28, old_dev);
            }
            let renderer = if c.word(1) != 0 {
                let r = e.mem.alloc(0x300);
                let new_dev = e.mem.alloc(8);
                e.mem.set_u32(new_dev, OBJ_VT);
                e.mem.set_u32(r + 0x288, new_dev);
                r
            } else {
                0
            };
            vec![renderer]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e9_3fb0,
        d3d_vb_blocks::material_copy_update(Ptr, u32) -> bool
    ))
    .family(&SHADER)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::F32])
    .float_sweep(6)
    .setup(|e, c| {
        setup_vb_world(e);
        for (i, g) in [0x011f_4998u32, 0x011f_499c, 0x011f_49a0]
            .into_iter()
            .enumerate()
        {
            e.mem
                .set_u32(g, 0x4000_0000 + u32::try_from(i).unwrap_or(0));
        }
        let rec = e.mem.alloc(0x4c);
        for off in (0x1cu32..0x44).step_by(4) {
            e.mem.set_u32(rec + off, c.f32(1).to_bits() ^ off);
        }
        e.mem.set_u32(rec + 0x3c, 0x7f80_0001);
        e.mem.set_u32(rec + 0x44, 7);
        if c.word(0) == 2 {
            let block = e.mem.alloc(0x0c);
            e.mem.set_u32(block, 0x3f80_0000);
            e.mem.set_u32(rec + 0x34, block);
        } else {
            e.mem.set_u32(rec + 0x34, 0);
        }
        let this = e.mem.alloc(0x48);
        e.mem
            .set_u32(this + 0x44, if c.word(0) == 0 { 7 } else { 5 });
        vec![this, rec]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_4050,
        d3d_vb_blocks::material_manager_apply(Ptr, u32)
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_vb_world(e);
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let this = e.mem.alloc(8);
        e.mem.set_u32(this, 0x0e0e_0000);
        e.mem.set_u8(this + 4, u8::from(c.word(0) != 0));
        vec![this, dev]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_4070,
        d3d_vb_blocks::material_manager_purge_record(Ptr, u32)
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_DELETE])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_vb_world(e);
        let this = e.mem.alloc(8);
        let rec = if c.word(0) == 0 {
            0
        } else {
            let r = e.mem.alloc(0x4c);
            if c.word(0) >= 2 {
                let copy = e.mem.alloc(0x48);
                e.mem.set_u32(r + 0x48, copy);
                if c.word(0) == 3 {
                    e.mem.set_u32(this, copy);
                }
            }
            r
        };
        vec![this, rec]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_40a0,
        d3d_vb_blocks::material_manager_purge_default(Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_DELETE])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_vb_world(e);
        let this = e.mem.alloc(8);
        if c.word(0) != 0 {
            let rec = e.mem.alloc(0x4c);
            let copy = e.mem.alloc(0x48);
            e.mem.set_u32(rec + 0x48, copy);
            e.mem.set_u32(this, copy);
            e.mem.set_u32(0x011f_4a64, rec);
        }
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_40d0,
        d3d_vb_blocks::material_manager_set_record(Ptr, u32)
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_NEW])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_vb_world(e);
        let rec = e.mem.alloc(0x4c);
        e.mem.set_u32(rec + 0x44, 7);
        let this = e.mem.alloc(8);
        if c.word(0) >= 1 {
            let copy = e.mem.alloc(0x48);
            e.mem
                .set_u32(copy + 0x44, if c.word(0) == 2 { 5 } else { 7 });
            e.mem.set_u32(rec + 0x48, copy);
            if c.word(0) == 1 {
                e.mem.set_u32(this, copy);
            }
        }
        vec![this, rec]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_4130,
        d3d_vb_blocks::material_manager_set_default(Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_NEW])
    .setup(|e, _| {
        setup_vb_world(e);
        let rec = e.mem.alloc(0x4c);
        e.mem.set_u32(rec + 0x44, 9);
        e.mem.set_u32(0x011f_4a64, rec);
        let this = e.mem.alloc(8);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn vb_blocks_chips_sets_and_chunks_all_twenty_one() {
    Diff::new(entry!(
        0x00e9_41a0,
        d3d_vb_blocks::vb_set_desc_init_usage(u32) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_vb_world(e);
        e.mem.set_u8(0x0126_f0d0, u8::from(c.word(0) != 0));
        let desc = e.mem.alloc(0x1c);
        if c.word(1) != 0 {
            e.mem.set_u32(desc + 8, 0x8000_0000);
        }
        vec![desc]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_41d0,
        d3d_vb_blocks::vb_set_take_fitting_block(Ptr, u32) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[5, 15, 35, 99])])
    .setup(|e, c| {
        setup_vb_world(e);
        let this = e.mem.alloc(0x44);
        let n0 = e.mem.alloc(0x44);
        let n1 = e.mem.alloc(0x44);
        let n2 = e.mem.alloc(0x44);
        e.mem.set_u32(n0 + 0x24, 10);
        e.mem.set_u32(n1 + 0x24, 20);
        e.mem.set_u32(n2 + 0x24, 40);
        e.mem.set_u32(n0 + 0x3c, n1);
        e.mem.set_u32(n1 + 0x40, n0);
        e.mem.set_u32(n1 + 0x3c, n2);
        e.mem.set_u32(n2 + 0x40, n1);
        e.mem.set_u32(this + 0x2c, n0);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_4220,
        d3d_vb_blocks::vb_set_insert_block_sorted(Ptr, u32)
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 5, 15, 50])])
    .setup(|e, c| {
        setup_vb_world(e);
        let this = e.mem.alloc(0x44);
        let node = e.mem.alloc(0x44);
        e.mem.set_u32(node + 0x24, c.word(0));
        if c.word(0) != 0 {
            let n0 = e.mem.alloc(0x44);
            let n1 = e.mem.alloc(0x44);
            e.mem.set_u32(n0 + 0x24, 10);
            e.mem.set_u32(n1 + 0x24, 30);
            e.mem.set_u32(n0 + 0x3c, n1);
            e.mem.set_u32(n1 + 0x40, n0);
            e.mem.set_u32(this + 0x2c, n0);
        }
        vec![this, node]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e9_4290, d3d_vb_blocks::vb_free_pools_shutdown()))
        .family(&SHADER)
        .goes_by_address(&[NI_DELETE, NI_FREE])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_vb_world(e);
            if c.word(0) != 0 {
                let c0 = e.mem.alloc(0x20);
                let c1 = e.mem.alloc(0x20);
                e.mem.set_u32(c0 + 0x18, c1);
                e.mem.set_u32(0x0126_fa58, c0);
                let b0 = e.mem.alloc(0x44);
                let b1 = e.mem.alloc(0x44);
                e.mem.set_u32(b0 + 0x3c, b1);
                e.mem.set_u32(0x0126_fa30, b0);
            }
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e9_42d0, d3d_vb_blocks::vb_block_clear(Ptr)))
        .family(&SHADER)
        .setup(|e, _| {
            setup_vb_world(e);
            let this = e.mem.alloc(0x44);
            e.mem.write(this, &[0xff; 0x44]);
            let arr = e.mem.alloc(0x10);
            e.mem.write(arr, &[0x77; 0x10]);
            e.mem.set_u32(this + 0x30, arr);
            e.mem.set_u16(this + 0x36, 3);
            vec![this]
        })
        .run()
        .assert_same();

    let configure = |diff: Diff| {
        diff.family(&SHADER)
            .goes_by_address(&[MAP_REMOVE_ALL, NI_FREE])
            .inputs(&[Input::Of(&[0, 1])])
            .setup(|e, c| {
                setup_vb_world(e);
                let this = e.mem.alloc(0x10);
                e.mem.set_u32(this + 4, 0x0e0a_0000);
                e.mem.set_u32(this + 8, 0x0e0b_0000);
                vec![this, c.word(0)]
            })
    };
    Diff::new(entry!(
        0x00e9_4390,
        d3d_vb_blocks::vb_chip_array_delete(Ptr, u32) -> Ptr
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e9_4810,
        d3d_vb_blocks::vb_set_map_base_delete(Ptr, u32) -> Ptr
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e9_4850,
        d3d_vb_blocks::vb_set_map_delete(Ptr, u32) -> Ptr
    ))
    .with(configure)
    .run()
    .assert_same();

    Diff::new(entry!(0x00e9_43c0, d3d_vb_blocks::vb_set_destruct(Ptr)))
        .family(&SHADER)
        .goes_by_address(&[NI_FREE])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_vb_world(e);
            let buf = e.mem.alloc(8);
            e.mem.set_u32(buf, OBJ_VT);
            let this = e.mem.alloc(0x2c);
            if c.word(0) != 0 {
                let chip0 = e.mem.alloc(0x44);
                e.mem.set_u32(chip0 + 8, buf);
                let chip1 = e.mem.alloc(0x44);
                let arr = e.mem.alloc(0x0c);
                e.mem.set_u32(arr, chip0);
                e.mem.set_u32(arr + 8, chip1);
                e.mem.set_u32(this + 0x10, buf);
                e.mem.set_u32(this + 0x20, arr);
                e.mem.set_u16(this + 0x26, 3);
                e.mem.set_u16(this + 0x28, 2);
            }
            vec![this]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e9_44f0, d3d_vb_blocks::vb_free_chips_refill()))
        .family(&SHADER)
        .goes_by_address(&[NI_NEW])
        .setup(|e, _| {
            setup_vb_world(e);
            let old = e.mem.alloc(0x44);
            e.mem.set_u32(0x0126_fa30, old);
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e9_4580,
        d3d_vb_blocks::vb_set_create_block(Ptr, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_NEW])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_vb_world(e);
        let mode = c.word(0);
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        e.register_double(OBJ_SLOT_BASE + 0x68, move |e, a| {
            if mode == 2 {
                0x8876_0001u32.into_ret()
            } else {
                e.mem.set_u32(a[5], 0x0e0b_0000);
                Ret::default()
            }
        });
        let this = e.mem.alloc(0x30);
        e.mem.set_u32(this + 4, 0x142);
        e.mem
            .set_u32(this + 8, if mode == 1 { 0x1000_0000 } else { 0x208 });
        e.mem.set_u32(this + 0x0c, 0x1000);
        e.mem.set_u32(this + 0x10, dev);
        e.mem.set_u32(this + 0x14, 0x200);
        e.mem.set_u32(this + 0x18, 1);
        vec![this, 0x40]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_4d70,
        d3d_vb_blocks::unshared_geometry_group_create() -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_NEW])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_vb_world(e);
        match c.word(0) {
            0 => e.register(NI_NEW, |_, _| 0u32.into_ret()),
            2 => e.mem.set_u32(0x0126_fa34, 0x0e0d_0000),
            _ => {}
        }
        vec![]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_84d0,
        d3d_vb_blocks::stream_invoke_and_advance(u32, u32, u32) -> u32
    ))
    .family(&SHADER)
    .setup(|e, _| {
        setup_vb_world(e);
        e.register(0x0e50_0000, |_, a| (a[1] + a[2]).into_ret());
        let obj = e.mem.alloc(0x10);
        e.mem.set_u32(obj + 4, 10);
        e.mem.set_u32(obj + 0x0c, 0x0e50_0000);
        vec![obj, 3, 4]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_8500,
        d3d_vb_blocks::vb_block_free_chunk(Ptr, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[ARRAY_SET_AT])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_vb_world(e);
        let c0 = e.mem.alloc(0x20);
        e.mem.set_u32(c0 + 0x0c, 0);
        e.mem.set_u32(c0 + 0x14, 0x10);
        let c2 = e.mem.alloc(0x20);
        e.mem.set_u32(c2 + 0x0c, 0x30);
        e.mem.set_u32(c2 + 0x14, 0x10);
        let arr = e.mem.alloc(0x0c);
        e.mem.set_u32(arr, c0);
        e.mem.set_u32(arr + 8, c2);
        let this = e.mem.alloc(0x34);
        e.mem.set_u32(this + 0x0c, 0x100);
        e.mem.set_u32(this + 0x20, 0x40);
        e.mem.set_u32(this + 0x28, 5);
        e.mem.set_u32(this + 0x30, arr);
        let old = e.mem.alloc(0x20);
        e.mem.set_u32(0x0126_fa58, old);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_85a0,
        d3d_vb_blocks::free_chunk_chain_refill()
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_NEW])
    .setup(|e, _| {
        setup_vb_world(e);
        vec![]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_8610,
        d3d_vb_blocks::free_chunk_chain_shutdown()
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_DELETE])
    .setup(|e, _| {
        setup_vb_world(e);
        let c0 = e.mem.alloc(0x20);
        let c1 = e.mem.alloc(0x20);
        e.mem.set_u32(c0 + 0x18, c1);
        e.mem.set_u32(c0 + 8, 1);
        e.mem.set_u32(0x0126_fa58, c0);
        vec![]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_8640,
        d3d_vb_blocks::vb_block_chunk_array_destruct(Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_FREE])
    .setup(|e, _| {
        setup_vb_world(e);
        let this = e.mem.alloc(0x34);
        e.mem.set_u32(this + 0x30, 0x0e0c_0000);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_8660,
        d3d_vb_blocks::vb_block_alloc_chunk(Ptr, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_NEW])
    .inputs(&[Input::Of(&[0x20, 0x81])])
    .goes_by_address(&[0x00a6_4330])
    .setup(|e, c| {
        setup_vb_world(e);
        let this = e.mem.alloc(0x34);
        e.mem.set_u32(this + 8, 0x0e0b_0000);
        e.mem.set_u32(this + 0x20, 0x40);
        e.mem.set_u32(this + 0x24, 0x80);
        e.mem.set_u32(this + 0x28, 0x90);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_86f0,
        d3d_vb_blocks::geometry_group_base_construct(Ptr) -> Ptr
    ))
    .family(&SHADER)
    .setup(|e, _| {
        setup_vb_world(e);
        let this = e.mem.alloc(0x0c);
        e.mem.write(this, &[0xaa; 0x0c]);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_8710,
        d3d_vb_blocks::geometry_group_base_destruct(Ptr)
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_vb_world(e);
        let this = e.mem.alloc(0x0c);
        if c.word(0) != 0 {
            let held = e.mem.alloc(8);
            e.mem.set_u32(held, OBJ_VT);
            e.mem.set_u32(this + 8, held);
        }
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_87c0,
        d3d_vb_blocks::dynamic_vb_alloc_range(Ptr, u32, u32, u32, u8, u8) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_vb_world(e);
        let mode = c.word(0);
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        e.register_double(OBJ_SLOT_BASE + 0x68, move |e, a| {
            if mode == 3 {
                0x8000_0000u32.into_ret()
            } else {
                e.mem.set_u32(a[5], 0x7700);
                Ret::default()
            }
        });
        let old_buf = e.mem.alloc(8);
        e.mem.set_u32(old_buf, OBJ_VT);
        let this = e.mem.alloc(0x18);
        e.mem.set_u32(this + 4, 0x52);
        e.mem.set_u32(this + 8, if mode == 0 { 0x10 } else { 0x50 });
        e.mem.set_u32(this + 0x0c, dev);
        e.mem
            .set_u32(this + 0x10, if mode == 3 { 0 } else { old_buf });
        e.mem
            .set_u32(this + 0x14, if mode == 1 { 0x20 } else { 0x48 });
        let out = e.mem.alloc(8);
        let size = if mode == 0 { 0x31 } else { 0x10 };
        vec![this, size, out, out + 4, c.word(1), c.word(2)]
    })
    .run()
    .assert_same();
}

#[test]
fn renderer_helpers_all_seventeen() {
    Diff::new(entry!(
        0x00e9_1ae0,
        d3d_renderer_helpers::creator_set_word(Ptr, u32)
    ))
    .family(&SHADER)
    .setup(|e, _| {
        setup_vb_world(e);
        vec![e.mem.alloc(8), 0x1234_5678]
    })
    .run()
    .assert_same();

    let setup_creators = |e: &mut Engine| {
        setup_vb_world(e);
        super::program_factory::setup_world(e);
        e.map(0x0103_a000, 0x1000);
        e.map(0x010b_c000, 0x1000);
        for (at, name) in [
            (0x010f_0054, b"hlsl".as_slice()),
            (0x010f_0aec, b"vsh"),
            (0x0103_a464, b"psh"),
            (0x010b_c868, b"vso"),
            (0x010b_c8a0, b"pso"),
        ] {
            e.mem.set_cstr(at, name);
        }
    };
    let configure = |diff: Diff| {
        diff.family(&SHADER)
            .goes_by_address(&[NI_NEW, 0x00ec_7690, 0x00ec_67aa, 0x00a6_42a0])
            .inputs(&[Input::Flag])
            .setup(move |e, c| {
                setup_creators(e);
                let creators = super::program_factory::make_string_map(e, 0x010f_0f50, 5, 1, &[]);
                e.mem.set_u32(0x0126_fa14, creators);
                if c.word(0) == 0 {
                    e.register(NI_NEW, |_, _| 0u32.into_ret());
                }
                vec![]
            })
    };
    Diff::new(entry!(
        0x00e9_1af0,
        d3d_renderer_helpers::register_single_shader_creator()
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e9_1b40,
        d3d_renderer_helpers::register_pair_a_shader_creator()
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e9_1b90,
        d3d_renderer_helpers::register_pair_b_shader_creator()
    ))
    .with(configure)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_1d50,
        d3d_renderer_helpers::format_list_add_unique(u32)
    ))
    .family(&SHADER)
    .goes_by_address(&[ALLOCATE_NODE])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_vb_world(e);
        if c.word(0) >= 1 {
            let n0 = e.mem.alloc(0x10);
            e.mem.set_u32(n0 + 8, 7);
            e.mem.set_u32(0x0126_f0f8, n0);
            e.mem.set_u32(0x0126_f0fc, n0);
            e.mem.set_u32(0x0126_f100, 1);
        }
        vec![if c.word(0) == 1 { 7 } else { 9 }]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_1dc0,
        d3d_renderer_helpers::renderer_sdm_init()
    ))
    .family(&SHADER)
    .goes_by_address(&[
        ALLOCATE_NODE,
        NI_ALLOC,
        NI_NEW,
        MEMSET,
        MAP_REMOVE_ALL,
        ARRAY_SET_AT,
        ARRAY_SET_SIZE,
        RENDERER_PASS_POOL_INIT,
        GET_FIXED_STRING,
        STRING_RELEASE,
        0x00aa_0390,
        0x00ec_7690,
        0x00ec_67aa,
        0x00a6_42a0,
    ])
    .inputs(&[Input::Flag])
    .setup(move |e, c| {
        setup_creators(e);
        super::dx9_renderer::install_sync(e);
        e.mem.set_u32(0x0126_f750, e.mem.u32(0x0109_b220));
        let handle = e.mem.alloc(0x20) + 8;
        e.register_double(0x00a5_b690, move |_, _| handle.into_ret());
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
            e.mem.set_u16(arr + 8, new_size as u16);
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
                    e.mem.set_u16(arr + 0x0a, (idx + 1) as u16);
                }
            }
            Ret::default()
        });
        e.mem.set_u8(0x0126_fa00, u8::from(c.word(0) != 0));
        vec![]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_1c80,
        d3d_renderer_helpers::renderer_sdm_shutdown()
    ))
    .family(&SHADER)
    .goes_by_address(&[
        INIT_RELEASE_FIRST,
        NI_FREE,
        MAP_REMOVE_ALL,
        GET_FIXED_STRING,
        STRING_RELEASE,
    ])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_vb_world(e);
        if c.word(0) != 0 {
            e.mem.set_u8(0x0126_fa00, 1);
            let obj = e.mem.alloc(8);
            e.mem.set_u32(obj, OBJ_VT);
            e.mem.set_u32(0x0126_fa3c, obj);
            e.mem.set_u32(0x0126_fa54, obj);
            let packer_table = e.mem.alloc(0x10);
            e.mem.set_u32(packer_table, OBJ_VT);
            e.mem.set_u32(0x0126_f550, packer_table);
        }
        vec![]
    })
    .goes_by_address(&[0x004e_d900])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_1e30,
        d3d_renderer_helpers::renderer_sdm_register(Ptr) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[REGISTER_STARTUP])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_vb_world(e);
        e.mem.set_u32(0x0126_fa04, c.word(0));
        vec![e.mem.alloc(4)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_5b60,
        d3d_renderer_helpers::vb_entry_construct(Ptr) -> Ptr
    ))
    .family(&SHADER)
    .setup(|e, _| {
        setup_vb_world(e);
        let this = e.mem.alloc(0x14);
        e.mem.write(this, &[0x33; 0x14]);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_5b80,
        d3d_renderer_helpers::vb_entry_cleanup(Ptr)
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_vb_world(e);
        let this = e.mem.alloc(0x14);
        if c.word(0) != 0 {
            let held = e.mem.alloc(8);
            e.mem.set_u32(held, OBJ_VT);
            e.mem.set_u32(this + 0x10, held);
        }
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_71d0,
        d3d_renderer_helpers::hlsl_vertex_shader_destruct(Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_FREE, GET_FIXED_STRING, STRING_RELEASE])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_vb_world(e);
        let this = e.mem.alloc(0x48);
        e.mem.set_u32(this + 0x3c, 0x0e01_0000);
        e.mem.set_u32(this + 0x40, 0x0e02_0000);
        if c.word(0) != 0 {
            let held = e.mem.alloc(8);
            e.mem.set_u32(held, OBJ_VT);
            e.mem.set_u32(this + 0x44, held);
        }
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_7790,
        d3d_renderer_helpers::constant_desc_construct(Ptr, u32, u32) -> Ptr
    ))
    .family(&SHADER)
    .inputs(&[
        Input::Of(&[0, 1, 2, 3, 4]),
        Input::Of(&[0, 1, 2, 3]),
        Input::Flag,
    ])
    .setup(|e, c| {
        setup_vb_world(e);
        let this = e.mem.alloc(0x8c);
        e.mem.write(this, &[0xaa; 0x8c]);
        let renderer = e.mem.alloc(0x5d8);
        let held = e.mem.alloc(8);
        e.mem.set_u32(held, OBJ_VT);
        e.mem.set_u32(renderer + 0x288, held);
        e.mem.set_u8(renderer + 0x5d4, u8::from(c.word(2) != 0));
        let rec = e.mem.alloc(0x110);
        e.mem
            .set_u32(rec + 0xc8, if c.word(0) == 0 { 0 } else { 0x400 });
        e.mem.set_u8(rec + 0xc5, c.word(0).to_le_bytes()[0]);
        e.mem.set_u8(rec + 0xcd, c.word(1).to_le_bytes()[0]);
        e.mem.set_u32(rec + 0xfc, c.word(2));
        e.mem.set_u32(rec + 0x10c, c.word(2));
        vec![this, renderer, rec]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_7870,
        d3d_renderer_helpers::constant_desc_delete(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_FREE, NI_DELETE])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_vb_world(e);
        let this = e.mem.alloc(0x8c);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_78a0,
        d3d_renderer_helpers::constant_desc_create(u32, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_NEW])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_vb_world(e);
        if c.word(0) == 0 {
            e.register(NI_NEW, |_, _| 0u32.into_ret());
        }
        let renderer = e.mem.alloc(0x5d8);
        let rec = e.mem.alloc(0x110);
        vec![renderer, rec]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_83f0,
        d3d_renderer_helpers::split_shader_path(u32, u32, u32, u32, u32) -> bool
    ))
    .family(&SHADER)
    .goes_by_address(&[SPLITPATH_S])
    .setup(|e, _| {
        setup_vb_world(e);
        vec![1, 2, 3, 4, 5]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_8910,
        d3d_renderer_helpers::constant_desc_base_construct(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_vb_world(e);
        let this = e.mem.alloc(0x8c);
        e.mem.write(this, &[0xaa; 0x8c]);
        let held = e.mem.alloc(8);
        e.mem.set_u32(held, OBJ_VT);
        e.mem.set_u32(this + 0x80, held);
        let renderer = if c.word(0) == 0 {
            0
        } else {
            let r = e.mem.alloc(0x290);
            if c.word(0) == 2 {
                e.mem.set_u32(r + 0x288, held);
            }
            r
        };
        vec![this, renderer]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_89c0,
        d3d_renderer_helpers::constant_desc_base_destruct(Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_FREE])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_vb_world(e);
        let this = e.mem.alloc(0x8c);
        for off in [
            0x8u32, 0xc, 0x10, 0x14, 0x30, 0x34, 0x38, 0x3c, 0x58, 0x5c, 0x60, 0x64,
        ] {
            e.mem.set_u32(this + off, 0x100 + off);
        }
        if c.word(0) != 0 {
            let held = e.mem.alloc(8);
            e.mem.set_u32(held, OBJ_VT);
            e.mem.set_u32(this + 0x80, held);
        }
        vec![this]
    })
    .run()
    .assert_same();
}
