//! Differential tests for `d3d_static_geometry` (22) and `d3d_fragment_shader` (32) —
//! 54 functions of `gamebryo-058`.

use super::d3d_shaders_core::{make_counted, make_fixed_string, setup_base, OBJ_SLOT_BASE, OBJ_VT};
use crate::configure::Configure;
use engine_core::entry;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::{d3d_fragment_shader, d3d_static_geometry, SHADER};

const MAP_GET_AT: u32 = 0x00a5_3c30;
const ARRAY_ADD: u32 = 0x00a6_4330;
const ARRAY_SET_AT: u32 = 0x00ba_3aa0;

const MEM_ALLOC: u32 = 0x00aa_3e40;
const MEM_FREE: u32 = 0x00aa_4060;
const NI_ALLOC: u32 = 0x00aa_1070;
const NI_FREE: u32 = 0x00aa_10f0;
const NI_NEW: u32 = 0x00aa_13e0;
const NI_DELETE: u32 = 0x00aa_1460;
const MEMSET: u32 = 0x00ec_61c0;
const MAP_REMOVE_AT: u32 = 0x00e9_1fd0;
const MAP_REMOVE_ALL: u32 = 0x00b6_01a0;
const MAP_SET_AT: u32 = 0x00b5_7ea0;
const IS_KIND_OF: u32 = 0x0043_b300;

fn setup_static_world(e: &mut Engine) {
    setup_base(e);
    e.map(0x011c_0000, 0x1000);
    e.map(0x011c_1000, 0x1000);
    e.mem.set_u32(0x011c_0cdc, 1);
    e.mem.set_u32(0x011c_0ce0, 0x8000);
    e.mem.set_u32(0x011c_0ce4, 0x40);
    e.mem.set_u32(0x011c_1118, 1);
    e.mem.set_u32(0x011b_f558, 1);
    e.register(MEM_ALLOC, |e, a| e.mem.alloc(a[1].max(4)).into_ret());
    e.register(MEM_FREE, |_, _| Ret::default());
    e.register(NI_ALLOC, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    e.register(NI_FREE, |_, _| Ret::default());
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    e.register(NI_DELETE, |_, _| Ret::default());
    e.register(MEMSET, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1].to_le_bytes()[0]);
        }
        a[0].into_ret()
    });
    e.register(MAP_REMOVE_AT, |_, _| 1u32.into_ret());
    e.register(MAP_REMOVE_ALL, |_, _| Ret::default());
    e.register(MAP_SET_AT, |_, _| Ret::default());
    e.register(ARRAY_ADD, |_, _| 0u32.into_ret());
    e.register(ARRAY_SET_AT, |_, _| Ret::default());
}

#[test]
fn vb_set_list_destroy_free_and_allocate() {
    Diff::new(entry!(
        0x00e9_4150,
        d3d_static_geometry::vb_set_remove_block_from_list(Ptr, u32)
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_static_world(e);
        let set = e.mem.alloc(0x34);
        let b0 = e.mem.alloc(0x44);
        let b1 = e.mem.alloc(0x44);
        let b2 = e.mem.alloc(0x44);
        e.mem.set_u32(b0 + 0x3c, b1);
        e.mem.set_u32(b1 + 0x40, b0);
        e.mem.set_u32(b1 + 0x3c, b2);
        e.mem.set_u32(b2 + 0x40, b1);
        let stranger = e.mem.alloc(0x44);
        let target = match c.word(0) {
            0 => stranger,
            1 => {
                e.mem.set_u32(set + 0x2c, b0);
                b0
            }
            2 => {
                e.mem.set_u32(set + 0x2c, b0);
                b1
            }
            _ => {
                e.mem.set_u32(set + 0x2c, b0);
                stranger
            }
        };
        vec![set, target]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_4330,
        d3d_static_geometry::vb_set_destroy_block(Ptr, u32)
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_static_world(e);
        if c.word(0) == 0 {
            return vec![0, 0];
        }
        let b0 = e.mem.alloc(0x44);
        let b1 = e.mem.alloc(0x44);
        let b2 = e.mem.alloc(0x44);
        e.mem.set_u32(b0 + 0x3c, b1);
        e.mem.set_u32(b1 + 0x40, b0);
        e.mem.set_u32(b1 + 0x3c, b2);
        e.mem.set_u32(b2 + 0x40, b1);
        if c.word(0) == 2 {
            let vb = e.mem.alloc(8);
            e.mem.set_u32(vb, OBJ_VT);
            e.mem.set_u32(b1 + 8, vb);
            let old_dump = e.mem.alloc(0x44);
            e.mem.set_u32(0x0126_fa30, old_dump);
        }
        vec![0, b1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_4490,
        d3d_static_geometry::vb_set_free_chip(Ptr, u32, u32)
    ))
    .family(&SHADER)
    .goes_by_address(&[ARRAY_SET_AT])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_static_world(e);
        let mode = c.word(0);
        let set = e.mem.alloc(0x34);
        let blocks = e.mem.alloc(0x10);
        let block = e.mem.alloc(0x44);
        let chunks = e.mem.alloc(0x10);
        if mode >= 2 {
            let chunk = e.mem.alloc(0x20);
            e.mem.set_u32(chunk + 0x0c, 0x70);
            e.mem.set_u32(chunk + 0x14, 0x10);
            e.mem.set_u32(chunks + 12, chunk);
        }
        e.mem.set_u32(block + 0x0c, 0x100);
        e.mem.set_u32(block + 0x20, 0x80);
        e.mem.set_u32(block + 0x24, 0x80);
        e.mem
            .set_u32(block + 0x28, if mode == 3 { 0xf0 } else { 0x70 });
        e.mem.set_u32(block + 0x30, chunks);
        if mode != 0 {
            e.mem.set_u32(blocks + 4, block);
        }
        e.mem.set_u32(set + 0x20, blocks);
        e.mem.set_u16(set + 0x26, 2);
        e.mem.set_u16(set + 0x28, 1);
        e.mem.set_u32(set + 0x2c, block);
        vec![set, 1, 3]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_4650,
        d3d_static_geometry::vb_set_allocate_chip(Ptr, u32, u8) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_NEW])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .goes_by_address(&[0x00a6_4330])
    .setup(|e, c| {
        setup_static_world(e);
        let mode = c.word(0);
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        e.register_double(OBJ_SLOT_BASE + 0x68, move |e, a| {
            if mode == 3 {
                0x8876_0001u32.into_ret()
            } else {
                e.mem.set_u32(a[5], 0x0e0b_0000);
                Ret::default()
            }
        });
        let set = e.mem.alloc(0x34);
        e.mem.set_u32(set + 0x0c, 0x80);
        e.mem.set_u32(set + 0x10, dev);
        e.mem.set_u32(set + 0x30, 0x100);
        if mode == 0 {
            let found = e.mem.alloc(0x44);
            e.mem.set_u32(found + 0x24, 0x200);
            e.mem.set_u32(found + 0x28, 0x200);
            e.mem.set_u32(set + 0x2c, found);
        }
        vec![set, 0x40, u32::from(mode == 2)]
    })
    .run()
    .assert_same();
}

#[test]
fn static_group_lifecycle_objects_and_chips() {
    Diff::new(entry!(
        0x00e9_46b0,
        d3d_static_geometry::static_group_purge(Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(&[MAP_REMOVE_AT, NI_DELETE])
    .inputs(&[Input::Flag])
    .goes_by_address(&[0x00aa_10f0])
    .setup(|e, c| {
        setup_static_world(e);
        let group = e.mem.alloc(0x1c);
        if c.word(0) != 0 {
            let map = group + 0x0c;
            e.mem.set_u32(map, OBJ_VT);
            e.register(OBJ_SLOT_BASE + 4, |_, a| {
                u32::from(a[1] == 12).wrapping_mul(2).into_ret()
            });
            let table = e.mem.alloc(12);
            e.mem.set_u32(map + 4, 3);
            e.mem.set_u32(map + 8, table);
            let i0 = e.mem.alloc(12);
            let i1 = e.mem.alloc(12);
            let i2 = e.mem.alloc(12);
            e.mem.set_u32(i0, i1);
            e.mem.set_u32(i0 + 4, 10);
            let block = e.mem.alloc(0x34);
            e.mem.set_u32(i0 + 8, block);
            e.mem.set_u32(i1 + 4, 11);
            e.mem.set_u32(i2 + 4, 12);
            let block = e.mem.alloc(0x34);
            e.mem.set_u32(i2 + 8, block);
            e.mem.set_u32(table, i0);
            e.mem.set_u32(table + 8, i2);
        }
        vec![group]
    })
    .run()
    .assert_same();

    let configure = |diff: Diff, slot: u32| {
        diff.family(&SHADER)
            .inputs(&[Input::Flag])
            .setup(move |e, c| {
                setup_static_world(e);
                let group = e.mem.alloc(0x1c);
                let owner = e.mem.alloc(0x40);
                if c.word(0) != 0 {
                    let data = e.mem.alloc(0x54);
                    e.mem.set_u32(data, OBJ_VT);
                    e.mem.set_u32(data + 8, group);
                    e.mem.set_u32(group + 4, 2);
                    e.mem.set_u32(owner + slot, data);
                }
                vec![group, owner]
            })
    };
    Diff::new(entry!(
        0x00e9_4740,
        d3d_static_geometry::static_group_remove_object(Ptr, Ptr)
    ))
    .with(|d| configure(d, 0x34u32))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e9_4d00,
        d3d_static_geometry::static_group_remove_object_ov2(Ptr, Ptr)
    ))
    .with(|d| configure(d, 0x28))
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e9_4db0,
        d3d_static_geometry::static_group_remove_object_ov3(Ptr, Ptr)
    ))
    .with(|d| configure(d, 0x1c))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_4770,
        d3d_static_geometry::static_group_release_chip(Ptr, Ptr, u32)
    ))
    .family(&SHADER)
    .goes_by_address(&[ARRAY_SET_AT])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_static_world(e);
        let set = e.mem.alloc(0x34);
        let blocks = e.mem.alloc(0x10);
        let block = e.mem.alloc(0x44);
        let chunks = e.mem.alloc(0x10);
        e.mem.set_u32(block, set);
        e.mem.set_u32(block + 4, 1);
        e.mem.set_u32(block + 0x30, chunks);
        e.mem.set_u32(blocks + 4, block);
        e.mem.set_u32(set + 0x20, blocks);
        let chip_vb = e.mem.alloc(0x20);
        e.mem.set_u32(chip_vb, 2);
        e.mem.set_u32(chip_vb + 4, block);
        e.mem.set_u32(chip_vb + 8, 0x5200);
        e.mem.set_u32(chunks + 8, chip_vb);
        let chip_empty = e.mem.alloc(0x20);
        let chips = e.mem.alloc(0x0c);
        e.mem.set_u32(chips, chip_vb);
        e.mem.set_u32(chips + 4, chip_empty);
        let data = e.mem.alloc(0x54);
        e.mem.set_u32(data + 0x20, 3);
        e.mem.set_u32(data + 0x28, chips);
        vec![0x9000, data, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_4890,
        d3d_static_geometry::static_group_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[MAP_REMOVE_ALL, NI_FREE, NI_DELETE])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_static_world(e);
        let group = e.mem.alloc(0x1c);
        e.mem.set_u32(group + 0x14, 0x7700);
        vec![group, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_48f0,
        d3d_static_geometry::static_group_add_object_ext(Ptr, Ptr, u32, Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(&[IS_KIND_OF])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        setup_static_world(e);
        let mode = c.word(0);
        let rtti = e.mem.alloc(8);
        e.mem
            .set_u32(rtti + 4, if mode == 1 { 0x011f_4a88 } else { 0 });
        e.register_double(OBJ_SLOT_BASE + 8, move |_, _| rtti.into_ret());
        e.register_double(IS_KIND_OF, move |_, _| u32::from(mode == 2).into_ret());
        let group = e.mem.alloc(0x1c);
        let geom = e.mem.alloc(0x40);
        e.mem.set_u32(geom, OBJ_VT);
        e.mem.set_u32(geom + 0x24, 1);
        e.mem.set_u32(geom + 0x28, 1);
        e.mem.set_u16(geom + 0x0c, 0x1001);
        let mut part = 0u32;
        if mode == 0 {
            e.mem.set_u32(geom + 0x34, 0x1234);
        } else if mode >= 3 {
            part = e.mem.alloc(0x2c);
            e.mem.set_u16(part + 0x22, if mode == 3 { 2 } else { 0 });
            if mode == 4 {
                e.mem.set_u32(part + 0x28, 0x5678);
            }
        }
        vec![group, geom, 0, part]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_4a30,
        d3d_static_geometry::static_group_add_object(Ptr, Ptr)
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_static_world(e);
        let group = e.mem.alloc(0x1c);
        let obj = e.mem.alloc(0x20);
        if c.word(0) != 0 {
            e.mem.set_u32(obj + 0x1c, 0x1111);
        }
        vec![group, obj]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_4a80,
        d3d_static_geometry::block_array_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_FREE])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_static_world(e);
        let arr = e.mem.alloc(0x10);
        e.mem.set_u32(arr + 4, 0x6600);
        vec![arr, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_4ab0,
        d3d_static_geometry::static_group_construct(Ptr) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_ALLOC, MEMSET])
    .setup(|e, _| {
        setup_static_world(e);
        vec![e.mem.alloc(0x1c)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_4b00,
        d3d_static_geometry::vb_set_construct(Ptr) -> Ptr
    ))
    .family(&SHADER)
    .setup(|e, _| {
        setup_static_world(e);
        let set = e.mem.alloc(0x34);
        e.mem.write(set, &[0xcc; 0x34]);
        vec![set]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_4b80,
        d3d_static_geometry::vb_set_create(u32, u32, u32, u32, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_NEW])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_static_world(e);
        if c.word(0) == 0 {
            e.register(NI_NEW, |_, _| 0u32.into_ret());
        }
        let dev = if c.word(0) == 2 {
            let d = e.mem.alloc(8);
            e.mem.set_u32(d, OBJ_VT);
            d
        } else {
            0
        };
        vec![0x10000, dev, 0x142, 0x8000_0000, 5]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_4c00,
        d3d_static_geometry::static_group_create() -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_NEW, NI_ALLOC, MEMSET])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_static_world(e);
        if c.word(0) == 0 {
            e.register(NI_NEW, |_, _| 0u32.into_ret());
        }
        Vec::new()
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_4c20,
        d3d_static_geometry::static_group_create_chip(Ptr, Ptr, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_NEW, MAP_SET_AT])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_static_world(e);
        let mode = c.word(0);
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let group = e.mem.alloc(0x1c);
        e.mem.set_u32(group + 8, dev);
        let strides = e.mem.alloc(8);
        e.mem.set_u32(strides, 0x20);
        e.mem.set_u32(strides + 4, 0x10);
        let data = e.mem.alloc(0x54);
        e.mem
            .set_u32(data + 0x0c, if mode == 0 { 0x142 } else { 0 });
        e.mem.set_u8(data + 0x14, u8::from(mode == 2));
        e.mem.set_u32(data + 0x1c, 0x40);
        e.mem.set_u32(data + 0x20, if mode == 0 { 2 } else { 1 });
        e.mem.set_u32(data + 0x24, strides);
        let held_set = e.mem.alloc(0x34);
        let block = e.mem.alloc(0x44);
        e.mem.set_u32(block + 0x24, 0x2000);
        e.mem.set_u32(block + 0x28, 0x2000);
        e.mem.set_u32(held_set + 0x10, dev);
        e.mem.set_u32(held_set + 0x0c, 0x2000);
        e.mem.set_u32(held_set + 0x2c, block);
        e.register_double(MAP_GET_AT, move |e, a| {
            if mode == 0 {
                e.mem.set_u32(a[2], held_set);
                1u32.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        vec![group, data, u32::from(mode == 0)]
    })
    .goes_by_address(&[0x00a5_3c30, 0x00a6_4330])
    .run()
    .assert_same();
}

#[test]
fn unshared_geometry_group_all() {
    Diff::new(entry!(
        0x00e9_4d30,
        d3d_static_geometry::unshared_group_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_DELETE])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_static_world(e);
        let group = e.mem.alloc(0x0c);
        e.mem
            .set_u32(0x0126_fa34, if c.word(0) != 0 { group } else { 0x1234 });
        vec![group, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_4de0,
        d3d_static_geometry::unshared_group_add_object(Ptr, Ptr)
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_static_world(e);
        let group = e.mem.alloc(0x0c);
        let obj = e.mem.alloc(0x20);
        if c.word(0) != 0 {
            e.mem.set_u32(obj + 0x1c, 0x4444);
        }
        vec![group, obj]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_4e30,
        d3d_static_geometry::unshared_group_create_chip(Ptr, Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_NEW])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_static_world(e);
        let mode = c.word(0);
        if mode == 3 {
            e.register(NI_NEW, |_, _| 0u32.into_ret());
        }
        e.mem.set_u8(0x0126_f0d0, u8::from(mode == 1));
        e.register(OBJ_SLOT_BASE + 0x68, |e, a| {
            e.mem.set_u32(a[5], 0x0e77_0000);
            0u32.into_ret()
        });
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let group = e.mem.alloc(0x0c);
        e.mem.set_u32(group + 8, dev);
        let strides = e.mem.alloc(8);
        e.mem.set_u32(strides, 0x18);
        let data = e.mem.alloc(0x54);
        e.mem.set_u32(data + 0x0c, 0x142);
        e.mem.set_u8(data + 0x14, u8::from(mode == 1));
        e.mem.set_u32(data + 0x1c, 0x20);
        e.mem.set_u32(data + 0x20, 1);
        e.mem.set_u32(data + 0x24, strides);
        vec![group, data, u32::from(mode == 2)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_4ee0,
        d3d_static_geometry::unshared_group_release_chip(Ptr, Ptr, u32)
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_DELETE])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_static_world(e);
        let vb = e.mem.alloc(8);
        e.mem.set_u32(vb, OBJ_VT);
        let chip_vb = e.mem.alloc(0x20);
        e.mem.set_u32(chip_vb + 8, vb);
        let chip_bare = e.mem.alloc(0x20);
        let chips = e.mem.alloc(0x0c);
        e.mem.set_u32(chips, chip_vb);
        e.mem.set_u32(chips + 4, chip_bare);
        let data = e.mem.alloc(0x54);
        e.mem.set_u32(data + 0x20, 3);
        e.mem.set_u32(data + 0x28, chips);
        vec![0, data, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn error_string_and_constant_map_lifecycle() {
    Diff::new(entry!(
        0x00e8_9d50,
        d3d_fragment_shader::xenon_error_string(u32) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[
        0,
        0x8000_4005,
        0x8007_000e,
        0x8007_0057,
        0x8007_0058,
        0x8876_017c,
        0x8876_0818,
        0x8876_0819,
        0x8876_081e,
        0x8876_0820,
        0x8876_0821,
        0x8876_0827,
        0x8876_0830,
        0x8876_0866,
        0x8876_0868,
        0x8876_086c,
        0x8876_086d,
    ])])
    .setup(|_, c| vec![c.word(0)])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00b7_e2b0,
        d3d_fragment_shader::constant_map_entry_array_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00ec_5fce])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_static_world(e);
        e.register(0x00ec_5fce, |_, _| Ret::default());
        let this = e.mem.alloc(0x10);
        if c.word(0) != 0 {
            let block = e.mem.alloc(0x10);
            e.mem.set_u32(block, 3);
            e.mem.set_u32(this + 4, block + 4);
        }
        vec![this, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00b7_e330,
        d3d_fragment_shader::constant_map_construct(Ptr, Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00a9_be80])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_static_world(e);
        e.register(0x00a9_be80, |_, a| a[0].into_ret());
        let this = e.mem.alloc(0x44);
        e.mem.write(this, &[0xcc; 0x44]);
        let renderer = if c.word(0) != 0 {
            let dev = e.mem.alloc(8);
            e.mem.set_u32(dev, OBJ_VT);
            let r = e.mem.alloc(0x8c0);
            e.mem.set_u32(r + 0x288, dev);
            e.mem.set_u32(r + 0x8b8, 0x4400);
            r
        } else {
            0
        };
        vec![this, renderer, 2]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00b7_e400,
        d3d_fragment_shader::constant_map_get_rtti(Ptr) -> u32
    ))
    .family(&SHADER)
    .setup(|_, _| vec![0x1000])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00b7_e410,
        d3d_fragment_shader::constant_map_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_DELETE])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_static_world(e);
        e.register(0x00b7_ce30, |_, _| Ret::default());
        let this = e.mem.alloc(0x44);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn fragment_shader_thunks_and_descriptors() {
    Diff::new(entry!(
        0x00bd_16e0,
        d3d_fragment_shader::fragment_shader_pre_process_pipeline(
            Ptr, u32, u32, u32, u32, u32, u32, u32
        ) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let this = e.mem.alloc(0x54);
        e.mem.set_u8(this + 0x10, u8::from(c.word(0) != 0));
        vec![this, 1, 2, 3, 4, 5, 6, 7]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_d230,
        d3d_fragment_shader::fragment_shader_initialize(Ptr, u32) -> bool
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00e8_0570])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let mode = c.word(0);
        e.register_double(0x00e8_0570, move |_, _| {
            (if mode == 1 { 0x100u32 } else { 0x101 }).into_ret()
        });
        let this = e.mem.alloc(0x54);
        e.mem.set_u8(this + 0x10, u8::from(mode == 0));
        vec![this, 9]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_d250,
        d3d_fragment_shader::fragment_shader_setup_rendering_pass(
            Ptr, u32, u32, u32, u32, u32, u32, u32
        ) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00e8_05b0])
    .setup(|e, _| {
        e.register(0x00e8_05b0, |_, a| a[0].wrapping_add(3).into_ret());
        vec![0x200, 1, 2, 3, 4, 5, 6, 7]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_d260,
        d3d_fragment_shader::fragment_shader_setup_transformations(
            Ptr, u32, u32, u32, u32, u32, u32, u32, u32
        ) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00e6_fe30])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_static_world(e);
        e.register(0x00e6_fe30, |_, _| Ret::default());
        let dev = e.mem.alloc(0x10);
        e.mem.set_u32(dev, OBJ_VT);
        let renderer = e.mem.alloc(0xb80);
        e.mem.set_u32(renderer + 0x288, dev);
        let rs = e.mem.alloc(0x10);
        e.mem.set_u32(rs, OBJ_VT);
        let this = e.mem.alloc(0x54);
        e.mem.set_u32(this + 0x18, renderer);
        e.mem.set_u32(renderer + 0x8b8, rs);
        e.mem.set_u32(this + 0x1c, rs);
        e.mem.set_u32(this + 0x38, u32::from(c.word(0) == 2));
        let prop = if c.word(0) == 0 {
            0
        } else {
            let p = e.mem.alloc(0x28);
            e.mem.set_u16(p + 0x24, 0x1234);
            p
        };
        let xform = e.mem.alloc(0x34);
        e.mem.set_f32(xform, 1.0);
        e.mem.set_f32(xform + 0x10, 1.0);
        e.mem.set_f32(xform + 0x20, 1.0);
        e.mem.set_f32(xform + 0x30, 1.0);
        vec![this, 1, 2, prop, 4, 5, 6, xform, 8]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_d2e0,
        d3d_fragment_shader::fragment_shader_setup_shader_programs(
            Ptr, u32, u32, u32, u32, u32, u32, u32, u32
        ) -> u32
    ))
    .family(&SHADER)
    .setup(|e, _| {
        setup_static_world(e);
        e.register(OBJ_SLOT_BASE + 4, |_, _| 0x42u32.into_ret());
        let this = e.mem.alloc(0x54);
        let pass = e.mem.alloc(0x68);
        e.mem.set_u32(pass, OBJ_VT);
        e.mem.set_u32(0x0126_f74c, pass);
        vec![this, 0, 2, 3, 4, 5, 6, 7, 8]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_d2f0,
        d3d_fragment_shader::fragment_shader_prepare_geometry(Ptr, u32, u32, u32, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00e8_12f0])
    .setup(|e, _| {
        e.register(0x00e8_12f0, |_, a| a[0].wrapping_add(a[4]).into_ret());
        vec![0x400, 1, 2, 3, 4]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_d300,
        d3d_fragment_shader::fragment_shader_post_render(
            Ptr, u32, u32, u32, u32, u32, u32, u32, u32
        ) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00a8_f3f0])
    .setup(|e, _| {
        e.register(0x00a8_f3f0, |_, a| a[0].wrapping_add(5).into_ret());
        vec![0x500, 1, 2, 3, 4, 5, 6, 7, 8]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_d310,
        d3d_fragment_shader::fragment_shader_post_process_pipeline(
            Ptr, u32, u32, u32, u32, u32, u32, u32
        ) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00e8_05f0])
    .setup(|e, _| {
        e.register(0x00e8_05f0, |_, a| a[0].wrapping_add(6).into_ret());
        vec![0x600, 1, 2, 3, 4, 5, 6, 7]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_d320,
        d3d_fragment_shader::fragment_shader_first_pass(Ptr) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00e8_0580])
    .setup(|e, _| {
        e.register(0x00e8_0580, |_, a| a[0].wrapping_add(7).into_ret());
        vec![0x700]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_d330,
        d3d_fragment_shader::fragment_shader_next_pass(Ptr) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00e8_0590])
    .setup(|e, _| {
        e.register(0x00e8_0590, |_, a| a[0].wrapping_add(8).into_ret());
        vec![0x800]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_d340,
        d3d_fragment_shader::fragment_shader_destroy_renderer_data(Ptr)
    ))
    .family(&SHADER)
    .setup(|e, _| {
        setup_static_world(e);
        let this = e.mem.alloc(0x54);
        e.mem.set_u8(this + 0x10, 1);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_d350,
        d3d_fragment_shader::fragment_shader_get_instance_desc(Ptr) -> Ptr
    ))
    .family(&SHADER)
    .setup(|_, _| vec![0x1000])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_d360,
        d3d_fragment_shader::instance_descriptor_get_rtti() -> Ptr
    ))
    .family(&SHADER)
    .setup(|_, _| Vec::new())
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_d370,
        d3d_fragment_shader::instance_descriptor_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_static_world(e);
        vec![e.mem.alloc(0x10), c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_d530,
        d3d_fragment_shader::fragment_instance_descriptor_get_rtti() -> Ptr
    ))
    .family(&SHADER)
    .setup(|_, _| Vec::new())
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_d540,
        d3d_fragment_shader::fragment_instance_descriptor_scalar_deleting_destructor(Ptr, u32)
            -> Ptr
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        let empty = setup_base(e);
        e.register(MEM_FREE, |_, _| Ret::default());
        let this = e.mem.alloc(0x18);
        let name = if c.word(0) != 0 {
            make_fixed_string(e, 2, 4)
        } else {
            empty
        };
        e.mem.set_u32(this + 4, name);
        vec![this, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_d580,
        d3d_fragment_shader::fragment_shader_get_rtti() -> Ptr
    ))
    .family(&SHADER)
    .setup(|_, _| Vec::new())
    .run()
    .assert_same();
}

#[test]
fn fragment_shader_passes_samplers_and_constants() {
    Diff::new(entry!(
        0x00e8_d3a0,
        d3d_fragment_shader::stage_query_texcoord_save_flag(Ptr) -> u8
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_static_world(e);
        e.mem.set_u16(0x0126_f958 + 2 * 0x0b, 2);
        let cache = e.mem.alloc(0xc0);
        if c.word(0) != 0 {
            e.mem.set_u8(cache + 2, 1);
            e.mem.set_u8(cache + 0x0b + 2, 0x5a);
            e.mem.set_u32(cache + 0x18 + 8, 0x1234);
        }
        let stage = e.mem.alloc(0x20);
        e.mem.set_u32(stage + 0x10, cache);
        vec![stage]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_d3d0,
        d3d_fragment_shader::fragment_shader_invoke_matrix_packer(Ptr, u32, u32, u32) -> u32
    ))
    .family(&SHADER)
    .setup(|e, _| {
        setup_static_world(e);
        e.register(0x0e40_1000, |_, a| a[0].wrapping_add(a[4]).into_ret());
        e.mem.set_u32(0x0126_f738 + 8, 0x0e40_1000);
        let owner = e.mem.alloc(0x140);
        e.mem.set_u32(owner + 0x134, 2);
        vec![owner, 5, 6, 7]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_d410,
        d3d_fragment_shader::fragment_shader_create_declaration(Ptr, u32, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_NEW, 0x00aa_1420, 0x0040_1050, 0x00ee_88b0])
    .setup(|e, _| {
        setup_static_world(e);
        e.register(0x00aa_1420, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
        e.register(0x0040_1050, |_, _| Ret::default());
        e.register(0x00ee_88b0, |_, a| a[0].into_ret());
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let renderer = e.mem.alloc(0x8c0);
        e.mem.set_u32(renderer + 0x288, dev);
        e.mem.set_u32(renderer + 0x6e8, 4);
        e.mem.set_u32(0x011f_4748, renderer);
        let this = e.mem.alloc(0x54);
        e.mem.set_u32(this, OBJ_VT);
        vec![this, 2, 1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_d450,
        d3d_fragment_shader::fragment_shader_set_alpha_override(
            Ptr, u32, u8, u8, u32, u8, u32
        ) -> bool
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        setup_static_world(e);
        super::setup_rsg_pools(e);
        e.register(0x00b7_1a10, |_, _| Ret::default());
        let table = e.mem.alloc(0x40);
        e.mem.set_u32(table + 0x20 + 12, 0x33);
        e.mem.set_u32(table + 0x20 + 20, 0x55);
        e.mem.set_u32(0x0126_f728, table);
        let pass = e.mem.alloc(0x68);
        if c.word(0) != 1 {
            e.mem.set_u32(0x0126_f74c, pass);
        }
        match c.word(0) {
            0 => vec![0, 1, 1, 0, 3, 0, 5],
            1 => vec![0, 0, 1, 0, 3, 0, 5],
            2 => vec![0, 0, 0, 0, 3, 0, 5],
            3 => vec![0, 0, 1, 0, 3, 0, 5],
            _ => vec![0, 0, 1, 1, 3, 1, 5],
        }
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_d590,
        d3d_fragment_shader::fragment_shader_append_render_pass(Ptr, Ptr) -> bool
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_static_world(e);
        let mode = c.word(0);
        let made = e.mem.alloc(0x68);
        e.mem.set_u32(made, OBJ_VT);
        e.mem.set_u32(made + 0x64, if mode == 1 { 1 } else { 2 });
        if mode == 0 {
            e.mem.set_u32(0x0126_f74c, made);
        }
        e.register_double(0x00e8_04d0, move |e, a| {
            e.mem.set_u32(a[0], made);
            Ret::default()
        });
        let num = e.mem.alloc(4);
        e.mem.set_u32(num, 7);
        vec![0, num]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_d5f0,
        d3d_fragment_shader::fragment_shader_set_gpu_program(Ptr, u32, Ptr, u32) -> bool
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00b7_9950])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
    .setup(|e, c| {
        setup_static_world(e);
        e.register(0x00b7_9950, |_, _| Ret::default());
        e.register(0x00b8_0600, |_, _| Ret::default());
        let pass = e.mem.alloc(0x68);
        let mode = c.word(0);
        if mode != 1 {
            e.mem.set_u32(0x0126_f74c, pass);
        }
        let prog = e.mem.alloc(0x10);
        e.mem.set_u32(prog + 8, mode.saturating_sub(2));
        vec![0, u32::from(mode == 0), prog, 9]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_d630,
        d3d_fragment_shader::fragment_shader_append_texture_sampler(
            Ptr, u32, Ptr, u32, u32, u32
        ) -> bool
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00a6_9d80, 0x00a9_2960, 0x00e7_ecd0])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8])])
    .setup(|e, c| {
        setup_static_world(e);
        e.register(0x00e7_ecd0, |_, _| Ret::default());
        let mode = c.word(0);
        // Set up a stage pool holding one preallocated stage so `create_new_stage` succeeds.
        let stage = e.mem.alloc(0x68);
        e.mem.set_u32(stage + 0x0c, 0xffff_ffff);
        let pool_items = e.mem.alloc(8);
        e.mem.set_u32(pool_items, stage);
        let pool = e.mem.alloc(0x18);
        e.mem.set_u32(pool, pool_items);
        e.mem.set_u32(pool + 4, 2);
        e.mem.set_u32(pool + 8, 1);
        e.mem.set_u32(0x0126_f6cc, pool);
        let pass = e.mem.alloc(0x68);
        let stages_arr = e.mem.alloc(0x10);
        e.mem.set_u32(pass + 0x24, stages_arr);
        e.mem.set_u16(pass + 0x28, 4);
        e.mem.set_u32(pass + 0x14, if mode == 2 { 0x10 } else { 0 });
        e.mem.set_u32(pass + 0x18, 1);
        if mode != 1 {
            e.mem.set_u32(0x0126_f74c, pass);
        }
        e.register_double(0x00a6_9d80, move |e, a| {
            let idx = match mode {
                3 => Some(2u32),
                4 => Some(8),
                5 => Some(9),
                6 => Some(10),
                _ => None,
            };
            if let Some(i) = idx {
                e.mem.set_u32(a[1], i);
                1u32.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register_double(0x00a9_2960, move |e, a| {
            if mode == 7 {
                e.mem.set_u32(a[1], 2);
                1u32.into_ret()
            } else {
                0u32.into_ret()
            }
        });
        let num = e.mem.alloc(4);
        vec![0, u32::from(mode == 0), num, 0x0e10_0000, 0, 0x12]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_dbe0,
        d3d_fragment_shader::fragment_shader_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_DELETE])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        let empty = setup_base(e);
        e.register(NI_DELETE, |_, _| Ret::default());

        let this = e.mem.alloc(0x54);
        e.mem.set_u32(this + 8, empty);
        e.mem.set_u32(this + 0x0c, empty);
        let desc_name = if c.word(0) != 0 {
            make_fixed_string(e, 2, 3)
        } else {
            empty
        };
        e.mem.set_u32(this + 0x40, desc_name);
        vec![this, c.word(1)]
    })
    .goes_by_address(&[0x00a8_f490])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_dc30,
        d3d_fragment_shader::fragment_shader_update_pipeline(
            Ptr, u32, u32, u32, u32, u32, u32, u32
        ) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00a8_f3e0])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_static_world(e);
        e.register(0x00a8_f3e0, |_, _| 2u32.into_ret());
        if c.word(0) != 0 {
            let pass = e.mem.alloc(0x68);
            let stages = e.mem.alloc(0x0c);
            let s0 = e.mem.alloc(0x68);
            let s1 = e.mem.alloc(0x68);
            let c0 = e.mem.alloc(0xb8);
            let c1 = e.mem.alloc(0xb8);
            e.mem.set_u32(s0 + 0x10, c0);
            e.mem.set_u32(s1 + 0x10, c1);
            e.mem.set_u32(stages, s0);
            e.mem.set_u32(stages + 8, s1);
            e.mem.set_u32(pass + 0x24, stages);
            e.mem.set_u32(pass + 0x18, 3);
            e.mem.set_u32(0x0126_f74c, pass);
        }
        let this = e.mem.alloc(0x40);
        let geom = e.mem.alloc(0x18);
        e.mem.set_u32(geom + 0x14, 0x77);
        vec![this, 1, 2, 3, geom, 5, 6, 7]
    })
    .family(&engine_core::typed::leaf::LEAVES)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_dca0,
        d3d_fragment_shader::fragment_shader_create_constant_map(Ptr, u32, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_NEW, 0x00a9_be80, 0x00c0_6f30, 0x00c0_6ee0])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        setup_static_world(e);
        e.register(0x00a9_be80, |_, a| a[0].into_ret());
        e.register(0x00c0_6f30, |_, _| Ret::default());
        e.register(0x00c0_6ee0, |_, _| Ret::default());
        let mode = c.word(0);
        if mode == 6 {
            e.register(NI_NEW, |_, _| 0u32.into_ret());
        }
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let renderer = e.mem.alloc(0x8c0);
        e.mem.set_u32(renderer + 0x288, dev);
        e.mem.set_u32(0x011f_4748, renderer);
        let pass = e.mem.alloc(0x68);
        if mode != 1 {
            e.mem.set_u32(0x0126_f74c, pass);
        }
        if mode == 4 {
            e.mem.set_u32(pass + 0x48, 0x0e11_0000);
        }
        let _ = make_counted(e, 1);
        match mode {
            0 => vec![0, 1, 0],
            1 | 2 | 4 | 6 => vec![0, 0, 0],
            3 => vec![0, 0, 1],
            _ => vec![0, 0, 2],
        }
    })
    .run()
    .assert_same();
}
