//! Differential tests for `d3d_pass` (23) and `d3d_program_cache` (17) — 40 functions of
//! `gamebryo-051`.

use super::d3d_shaders_core::{
    make_counted, make_fixed_cstr as make_fixed_string, setup_base as setup_world, OBJ_SLOT_BASE,
    OBJ_VT,
};
use engine_core::entry;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::{d3d_pass, d3d_program_cache, SHADER};

#[test]
fn d3d_pass_pools_limits_and_renderer() {
    Diff::new(entry!(0x00e8_0150, d3d_pass::init_pass_pool()))
        .family(&SHADER)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_world(e);
            let ok = c.word(0) != 0;
            e.register_double(0x00aa_3e40, move |e, a| {
                if ok {
                    e.mem.alloc(a[1]).into_ret()
                } else {
                    0u32.into_ret()
                }
            });
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e8_0620, d3d_pass::init_pass_and_stage_pools()))
        .family(&SHADER)
        .goes_by_address(&[0x00e7_ec90])
        .setup(|e, _| {
            setup_world(e);
            e.register(0x00aa_3e40, |e, a| e.mem.alloc(a[1]).into_ret());
            e.register(0x00e7_ec90, |_, _| Ret::default());
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e7_f830, d3d_pass::set_max_blend_stages(u32)))
        .family(&SHADER)
        .setup(|e, _| {
            setup_world(e);
            vec![8]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e7_f840, d3d_pass::set_max_textures(u32)))
        .family(&SHADER)
        .setup(|e, _| {
            setup_world(e);
            vec![4]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e7_f850, d3d_pass::set_max_samplers(u32)))
        .family(&SHADER)
        .setup(|e, _| {
            setup_world(e);
            vec![16]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e7_f920, d3d_pass::set_renderer(u32)))
        .family(&SHADER)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            setup_world(e);
            let old = e.mem.alloc(8);
            e.mem.set_u32(old, OBJ_VT);
            if c.word(1) != 0 {
                e.mem.set_u32(0x0126_f720, old);
            }
            let r = if c.word(0) != 0 {
                let dev = e.mem.alloc(8);
                e.mem.set_u32(dev, OBJ_VT);
                let ren = e.mem.alloc(0x900);
                e.mem.set_u32(ren + 0x288, dev);
                e.mem.set_u32(ren + 0x8b8, 0x55);
                ren
            } else {
                0
            };
            vec![r]
        })
        .run()
        .assert_same();
}

#[test]
fn d3d_pass_stage_arrays_and_chain_nodes() {
    Diff::new(entry!(
        0x00e7_fb80,
        d3d_pass::stage_array_set_at(Ptr, u32, Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00ec_658f, 0x00e7_ecd0])
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        e.register(0x00ec_658f, |_, _| 0u32.into_ret());
        e.register(0x00e7_ecd0, |_, _| Ret::default());
        let old = e.mem.alloc(0x68);
        e.mem.set_u32(old + 0x60, 1);
        let new_stage = e.mem.alloc(0x68);
        e.mem.set_u32(new_stage + 0x60, 2);
        let elems = e.mem.alloc(0x10);
        e.mem.set_u32(elems, old);
        let arr = e.mem.alloc(0x10);
        e.mem.set_u32(arr + 4, elems);
        e.mem.set_u16(arr + 8, 4);
        e.mem.set_u16(arr + 0xa, 2);
        e.mem.set_u16(arr + 0xc, 1);
        let slot = e.mem.alloc(4);
        e.mem
            .set_u32(slot, if c.word(1) != 0 { new_stage } else { 0 });
        vec![arr, c.word(0), slot]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e7_fc30, d3d_pass::stage_array_remove_all(Ptr)))
        .family(&SHADER)
        .goes_by_address(&[0x00e7_ecd0])
        .setup(|e, _| {
            setup_world(e);
            e.register(0x00e7_ecd0, |_, _| Ret::default());
            let s1 = e.mem.alloc(0x68);
            e.mem.set_u32(s1 + 0x60, 2);
            let s2 = e.mem.alloc(0x68);
            e.mem.set_u32(s2 + 0x60, 1);
            let elems = e.mem.alloc(0x0c);
            e.mem.set_u32(elems, s1);
            e.mem.set_u32(elems + 8, s2);
            let arr = e.mem.alloc(0x10);
            e.mem.set_u32(arr + 4, elems);
            e.mem.set_u16(arr + 0xa, 3);
            e.mem.set_u16(arr + 0xc, 2);
            vec![arr]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e7_fcd0,
        d3d_pass::stage_pointer_array_delete(Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00e7_ecd0])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        e.register(0x00e7_ecd0, |_, _| Ret::default());
        e.register(0x00aa_4060, |_, _| Ret::default());
        if c.word(0) == 0 {
            return vec![0];
        }
        let s1 = e.mem.alloc(0x68);
        e.mem.set_u32(s1 + 0x60, 1);
        let s2 = e.mem.alloc(0x68);
        e.mem.set_u32(s2 + 0x60, 2);
        let blk = e.mem.alloc(0x10);
        e.mem.set_u32(blk, 3);
        e.mem.set_u32(blk + 4, s1);
        e.mem.set_u32(blk + 0xc, s2);
        vec![blk + 4]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_fd20,
        d3d_pass::stage_array_set_size(Ptr, u32)
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00e7_ecd0, 0x00c1_d790])
    .inputs(&[Input::Of(&[0, 1, 4, 6])])
    .setup(|e, c| {
        setup_world(e);
        e.register(0x00e7_ecd0, |_, _| Ret::default());
        e.register(0x00aa_4060, |_, _| Ret::default());
        e.register(0x00c1_d790, |e, a| {
            let blk = e.mem.alloc(4 + 4 * a[0].max(1));
            e.mem.set_u32(blk, a[0]);
            (blk + 4).into_ret()
        });
        let s1 = e.mem.alloc(0x68);
        e.mem.set_u32(s1 + 0x60, 2);
        let s2 = e.mem.alloc(0x68);
        e.mem.set_u32(s2 + 0x60, 1);
        let blk = e.mem.alloc(0x14);
        e.mem.set_u32(blk, 4);
        e.mem.set_u32(blk + 4, s1);
        e.mem.set_u32(blk + 8, s2);
        let arr = e.mem.alloc(0x10);
        e.mem.set_u32(arr + 4, blk + 4);
        e.mem.set_u16(arr + 8, 4);
        e.mem.set_u16(arr + 0xa, 2);
        e.mem.set_u16(arr + 0xc, 2);
        vec![arr, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_0020,
        d3d_pass::stage_array_construct(Ptr, u32, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00c1_d790])
    .inputs(&[Input::Of(&[0, 4])])
    .setup(|e, c| {
        setup_world(e);
        e.register(0x00c1_d790, |e, a| e.mem.alloc(4 * a[0].max(1)).into_ret());
        let arr = e.mem.alloc(0x10);
        vec![arr, c.word(0), 2]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_fe70,
        d3d_pass::stage_array_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_world(e);
        e.register(0x00aa_4060, |_, _| Ret::default());
        let blk = e.mem.alloc(8);
        let arr = e.mem.alloc(0x10);
        e.mem.set_u32(arr + 4, blk + 4);
        vec![arr, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e7_fc80, d3d_pass::chain_node_destruct(Ptr)))
        .family(&SHADER)
        .setup(|e, _| {
            setup_world(e);
            e.register(0x00aa_4060, |_, _| Ret::default());
            let empty_arr = e.mem.alloc(8) + 4;
            let counted_arr = e.mem.alloc(12) + 4;
            e.mem.set_u32(counted_arr - 4, 2);
            e.mem.set_u32(counted_arr, OBJ_VT);
            let n2 = e.mem.alloc(12);
            e.mem.set_u32(n2, counted_arr);
            let n1 = e.mem.alloc(12);
            e.mem.set_u32(n1, empty_arr);
            e.mem.set_u32(n1 + 8, n2);
            vec![n1]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e7_f900,
        d3d_pass::chain_node_scalar_deleting_destructor(Ptr, u8) -> Ptr
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_world(e);
        e.register(0x00aa_4060, |_, _| Ret::default());
        let node = e.mem.alloc(12);
        vec![node, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn d3d_pass_lifecycle_and_rendering() {
    Diff::new(entry!(0x00e8_00f0, d3d_pass::construct(Ptr) -> Ptr))
        .family(&SHADER)
        .goes_by_address(&[0x00c1_d790])
        .setup(|e, _| {
            setup_world(e);
            e.mem.set_u32(0x011b_f558, 4);
            e.register(0x00c1_d790, |e, a| e.mem.alloc(4 * a[0].max(1)).into_ret());
            let pass = e.mem.alloc(0x68);
            vec![pass]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e7_fea0, d3d_pass::destruct(Ptr)))
        .family(&SHADER)
        .goes_by_address(&[0x00aa_10f0, 0x00aa_1460, 0x00e7_ecd0])
        .setup(|e, _| {
            setup_world(e);
            for addr in [0x00aa_10f0, 0x00aa_1460, 0x00e7_ecd0, 0x00aa_4060] {
                e.register(addr, |_, _| Ret::default());
            }
            let pass = e.mem.alloc(0x68);
            let grp = e.mem.alloc(0x14);
            e.mem.set_u32(pass + 0x30, grp);
            let value = make_counted(e, 1);
            e.mem.set_u32(pass + 0x44, value);
            e.mem.set_u32(pass + 0x38, 0x3838);
            let stages = e.mem.alloc(4) + 4;
            e.mem.set_u32(pass + 0x24, stages);
            vec![pass]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e8_0080,
        d3d_pass::vector_deleting_destructor(Ptr, u8) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00aa_10f0, 0x00e7_ecd0, 0x00aa_1490, 0x00aa_1460])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_world(e);
        for addr in [
            0x00aa_10f0,
            0x00e7_ecd0,
            0x00aa_4060,
            0x00aa_1490,
            0x00aa_1460,
        ] {
            e.register(addr, |_, _| Ret::default());
        }
        let blk = e.mem.alloc(4 + 2 * 0x68);
        e.mem.set_u32(blk, 2);
        vec![blk + 4, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e8_0190, d3d_pass::delete_or_recycle(Ptr)))
        .family(&SHADER)
        .goes_by_address(&[0x00aa_10f0, 0x00e7_ecd0, 0x00e7_ec00])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_world(e);
            for addr in [0x00aa_10f0, 0x00e7_ecd0, 0x00e7_ec00] {
                e.register(addr, |_, _| Ret::default());
            }
            let pool = e.mem.alloc(0x10);
            e.mem.set_u32(0x0126_f72c, pool);
            let pass = e.mem.alloc(0x68);
            e.mem.set_u32(pass, OBJ_VT);
            let value = make_counted(e, 1);
            e.mem.set_u32(pass + 0x34, value);
            e.mem.set_u8(pass + 0x61, c.word(0).to_le_bytes()[0]);
            vec![pass]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e8_02b0,
        d3d_pass::set_stage(Ptr, u32, Ptr) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00e7_ecd0, 0x00ec_658f, 0x00c1_d790])
    .inputs(&[Input::Of(&[0, 1, 2, 4, 8]), Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        e.mem.set_u32(0x011b_f558, 2);
        e.mem.set_u32(0x011b_f560, 8);
        e.mem.set_u32(0x0126_f734, 1);
        for addr in [0x00e7_ecd0, 0x00ec_658f, 0x00aa_4060] {
            e.register(addr, |_, _| Ret::default());
        }
        e.register(0x00c1_d790, |e, a| {
            let blk = e.mem.alloc(4 + 4 * a[0].max(1));
            e.mem.set_u32(blk, a[0]);
            (blk + 4).into_ret()
        });
        let blk = e.mem.alloc(0x24);
        e.mem.set_u32(blk, 4);
        let pass = e.mem.alloc(0x68);
        e.mem.set_u32(pass + 0x14, 2);
        e.mem.set_u32(pass + 0x24, blk + 4);
        e.mem.set_u16(pass + 0x28, 4);
        e.mem.set_u16(pass + 0x2e, 2);
        let stage = if c.word(1) != 0 {
            let s = e.mem.alloc(0x70);
            e.mem.set_u32(s + 8, 1);
            e.mem.set_u32(s + 0x60, 1);
            s
        } else {
            0
        };
        vec![pass, c.word(0), stage]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_f7d0,
        d3d_pass::post_process_rendering_pass(Ptr, u32) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let pass = e.mem.alloc(0x68);
        if c.word(0) != 0 {
            let grp = e.mem.alloc(0x18);
            e.mem.set_u32(pass + 0x30, grp);
        }
        vec![pass, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_f7f0,
        d3d_pass::check_free_stages(Ptr, u32, u32) -> bool
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[1, 6, 7]), Input::Of(&[1, 2, 4])])
    .setup(|e, c| {
        setup_world(e);
        e.mem.set_u32(0x011b_f558, 8);
        e.mem.set_u32(0x011b_f55c, 4);
        let pass = e.mem.alloc(0x68);
        e.mem.set_u32(pass + 0x14, 2);
        e.mem.set_u32(pass + 0x1c, 1);
        vec![pass, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_f860,
        d3d_pass::setup_rendering_pass(Ptr, u32, u32, u32, u32, u32, u32, u32, u32) -> u8
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00e7_eb00, 0x00e7_dd50])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        e.mem.set_u32(0x011b_f560, 4);
        e.register(0x00e7_eb00, |_, _| 1u32.into_ret());
        e.register(0x00e7_dd50, |_, _| Ret::default());
        let state = e.mem.alloc(8);
        e.mem.set_u32(state, OBJ_VT);
        e.mem.set_u32(0x0126_f728, state);
        e.mem.set_u32(0x0126_f714, state);
        let pass = e.mem.alloc(0x68);
        let stages = e.mem.alloc(0x10);
        let s0 = e.mem.alloc(0x68);
        e.mem.set_u8(s0 + 0x64, 1);
        let s1 = e.mem.alloc(0x68);
        e.mem.set_u32(stages, s0);
        e.mem.set_u32(stages + 4, s1);
        e.mem.set_u32(pass + 0x24, stages);
        e.mem.set_u16(pass + 0x2a, 3);
        e.mem.set_u8(pass + 0x60, 1);
        if c.word(0) != 0 {
            let vs = e.mem.alloc(8);
            e.mem.set_u32(vs, OBJ_VT);
            e.mem.set_u32(pass + 0x5c, vs);
        }
        if c.word(1) != 0 {
            let grp = e.mem.alloc(0x14);
            let ent = e.mem.alloc(0x10);
            e.mem.set_u32(ent, 7);
            e.mem.set_u32(ent + 4, 1);
            e.mem.set_u32(grp + 8, ent);
            e.mem.set_u32(pass + 0x30, grp);
        }
        vec![pass, 0, 0, 0, 0, 0, 0, 0, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_f990,
        d3d_pass::setup_shader_programs(Ptr, u32, u32, u32, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_world(e);
        e.mem.set_u32(0x011b_f558, 2);
        let state = e.mem.alloc(8);
        e.mem.set_u32(state, OBJ_VT);
        e.mem.set_u32(0x0126_f728, state);
        let pass = e.mem.alloc(0x68);
        let mode = c.word(0);
        if mode == 0 {
            let ps = e.mem.alloc(8);
            let vs = e.mem.alloc(8);
            let map = e.mem.alloc(8);
            e.mem.set_u32(ps, OBJ_VT);
            e.mem.set_u32(vs, OBJ_VT);
            e.mem.set_u32(map, OBJ_VT);
            e.mem.set_u32(pass + 0x34, map);
            e.mem.set_u32(pass + 0x44, ps);
            e.mem.set_u32(pass + 0x48, map);
            e.mem.set_u32(pass + 0x5c, vs);
            let stages = e.mem.alloc(8);
            let st = e.mem.alloc(0x68);
            let cache = e.mem.alloc(0x80);
            e.mem.set_u32(st + 0x10, cache);
            e.mem.set_u32(stages, st);
            e.mem.set_u32(pass + 0x18, 1);
            e.mem.set_u32(pass + 0x24, stages);
            return vec![pass, 0x1234, 2, 3, 4, 5, 6, 7, 8, 9];
        }
        let buf = e.mem.alloc(0x18);
        if mode == 1 {
            e.mem.set_u32(buf + 0xc, 0xabcd);
            return vec![pass, 0, 0, 0, buf, 0, 0, 0, 0, 0];
        }
        e.mem.set_u32(buf + 0x10, 0x52);
        if mode == 2 {
            let part = e.mem.alloc(0x2c);
            e.mem.set_u32(part + 0x28, buf);
            return vec![pass, 0, 0, part, 0, 0, 0, 0, 0, 0];
        }
        let geom = e.mem.alloc(0xbc);
        let gdata = e.mem.alloc(0x38);
        e.mem.set_u32(geom + 0xb8, gdata);
        e.mem.set_u32(gdata + 0x34, buf);
        vec![pass, geom, 0, 0, 0, 0, 0, 0, 0, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn d3d_program_cache_containers_and_io() {
    Diff::new(entry!(
        0x00e8_dd60,
        d3d_program_cache::get_platform_specific_code_id(Ptr) -> u32
    ))
    .family(&SHADER)
    .setup(|_, _| vec![0])
    .run()
    .assert_same();

    Diff::new(entry!(0x00e8_ea10, d3d_program_cache::get_rtti(Ptr) -> u32))
        .family(&SHADER)
        .setup(|_, _| vec![0])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e8_de70,
        d3d_program_cache::resource_set_remove_all(Ptr)
    ))
    .family(&SHADER)
    .setup(|e, _| {
        setup_world(e);
        let o1 = make_counted(e, 1);
        let o2 = make_counted(e, 2);
        let base = e.mem.alloc(0xc);
        e.mem.set_u32(base, o1);
        e.mem.set_u32(base + 8, o2);
        let set = e.mem.alloc(0xc);
        e.mem.set_u32(set, base);
        e.mem.set_u32(set + 4, 3);
        e.mem.set_u32(set + 8, 3);
        vec![set]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_ded0,
        d3d_program_cache::program_map_set_value(Ptr, u32, u32, u32)
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let k1 = make_fixed_string(e, 2, b"old");
        let k2 = make_fixed_string(e, 1, b"new");
        let kslot = e.mem.alloc(4);
        e.mem.set_u32(kslot, k2);
        let v1 = make_counted(e, 1);
        let v2 = if c.word(0) != 0 {
            make_counted(e, 2)
        } else {
            0
        };
        let item = e.mem.alloc(0xc);
        e.mem.set_u32(item + 4, k1);
        e.mem.set_u32(item + 8, v1);
        vec![0, item, kslot, v2]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_e1d0,
        d3d_program_cache::program_map_set_at(Ptr, u32, u32)
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let empty = setup_world(e);
        e.register_double(OBJ_SLOT_BASE + 4, move |e, _| {
            let item = e.mem.alloc(0xc);
            e.mem.set_u32(item + 4, empty);
            item.into_ret()
        });
        let key = make_fixed_string(e, 1, b"k");
        let kslot = e.mem.alloc(4);
        e.mem.set_u32(kslot, key);
        let val = make_counted(e, 2);
        let tbl = e.mem.alloc(0x10);
        if c.word(0) != 0 {
            let existing = e.mem.alloc(0xc);
            e.mem.set_u32(existing + 4, key);
            let value = make_counted(e, 1);
            e.mem.set_u32(existing + 8, value);
            e.mem.set_u32(tbl + 4 * (key % 4), existing);
        }
        let map = e.mem.alloc(0x10);
        e.mem.set_u32(map, OBJ_VT);
        e.mem.set_u32(map + 4, 4);
        e.mem.set_u32(map + 8, tbl);
        vec![map, kslot, val]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_e290,
        d3d_program_cache::string_set_realloc(Ptr, u32)
    ))
    .goes_by_address(&[0x00a6_44a0])
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 2, 4])])
    .setup(|e, c| {
        let empty = setup_world(e);
        e.register_double(0x00a6_3ae0, move |e, a| {
            let blk = e.mem.alloc(4 * a[0].max(1));
            for i in 0..a[0] {
                e.mem.set_u32(blk + 4 * i, empty);
            }
            blk.into_ret()
        });
        e.register(0x00a6_44a0, |_, _| Ret::default());
        let s1 = make_fixed_string(e, 1, b"a");
        let base = e.mem.alloc(8);
        e.mem.set_u32(base, s1);
        let arr = e.mem.alloc(0xc);
        e.mem.set_u32(arr, base);
        e.mem.set_u32(arr + 4, 2);
        e.mem.set_u32(arr + 8, 1);
        vec![arr, c.word(0)]
    })
    .goes_by_address(&[0x00a6_3ae0])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_e330,
        d3d_program_cache::string_set_add(Ptr, u32)
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let empty = setup_world(e);
        e.register_double(0x00a6_3ae0, move |e, a| {
            let blk = e.mem.alloc(4 * a[0].max(1));
            for i in 0..a[0] {
                e.mem.set_u32(blk + 4 * i, empty);
            }
            blk.into_ret()
        });
        e.register(0x00a6_44a0, |_, _| Ret::default());
        let s = make_fixed_string(e, 1, b"x");
        let slot = e.mem.alloc(4);
        e.mem.set_u32(slot, s);
        let arr = e.mem.alloc(0xc);
        if c.word(0) != 0 {
            let base = e.mem.alloc(4);
            e.mem.set_u32(base, empty);
            e.mem.set_u32(arr, base);
            e.mem.set_u32(arr + 4, 1);
            e.mem.set_u32(arr + 8, 1);
        }
        vec![arr, slot]
    })
    .goes_by_address(&[0x00a6_3ae0])
    .goes_by_address(&[0x00a6_44a0])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_e3a0,
        d3d_program_cache::resource_set_realloc(Ptr, u32)
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00c1_d790])
    .inputs(&[Input::Of(&[0, 2, 4])])
    .goes_by_address(&[0x00a4_7600])
    .setup(|e, c| {
        setup_world(e);
        e.register(0x00c1_d790, |e, a| e.mem.alloc(4 * a[0].max(1)).into_ret());
        e.register(0x00a4_7600, |_, _| Ret::default());
        let o1 = make_counted(e, 1);
        let base = e.mem.alloc(8);
        e.mem.set_u32(base, o1);
        let set = e.mem.alloc(0xc);
        e.mem.set_u32(set, base);
        e.mem.set_u32(set + 4, 2);
        e.mem.set_u32(set + 8, 1);
        vec![set, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_ea60,
        d3d_program_cache::resource_set_add(Ptr, u32)
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00c1_d790])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_world(e);
        e.register(0x00c1_d790, |e, a| e.mem.alloc(4 * a[0].max(1)).into_ret());
        e.register(0x00a4_7600, |_, _| Ret::default());
        let o = make_counted(e, 1);
        let slot = e.mem.alloc(4);
        e.mem.set_u32(slot, o);
        let set = e.mem.alloc(0xc);
        if c.word(0) != 0 {
            let base = e.mem.alloc(4);
            e.mem.set_u32(set, base);
            e.mem.set_u32(set + 4, 1);
            e.mem.set_u32(set + 8, 1);
        }
        vec![set, slot]
    })
    .goes_by_address(&[0x00a4_7600])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_dd70,
        d3d_program_cache::save_debug_hlsl_file(Ptr, u32, u32) -> bool
    ))
    .family(&SHADER)
    .goes_by_address(&[
        0x00ee_8d20,
        0x00ec_65a6,
        0x00ec_6e30,
        0x00aa_2a00,
        0x00aa_1ab0,
        0x00aa_1a20,
    ])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_world(e);
        let mode = c.word(0);
        e.register_double(0x00ee_8d20, move |_, _| u32::from(mode != 0).into_ret());
        e.register(0x00ec_65a6, |e, a| {
            let s = e.mem.cstr(a[2]);
            e.mem.set_cstr(a[0], &s);
            0u32.into_ret()
        });
        e.register(0x00aa_2a00, |_, _| 1u32.into_ret());
        e.register(0x00ec_6e30, |e, a| {
            let s = e.mem.cstr(a[0]);
            s.iter()
                .rposition(|b| u32::from(*b) == a[1])
                .map_or(0, |i| a[0] + u32::try_from(i).unwrap_or(0))
                .into_ret()
        });
        e.register_double(0x00aa_1ab0, move |_, _| u32::from(mode >= 2).into_ret());
        e.map(0x011a_c000, 0x1000);
        e.mem.set_u32(0x011a_c230, OBJ_SLOT_BASE + 0x24);
        e.mem.set_u32(0x011a_c22c, OBJ_SLOT_BASE + 0x24);
        let file = e.mem.alloc(0x10);
        e.mem.set_u32(file, OBJ_VT);
        e.mem.set_u32(file + 0xc, OBJ_SLOT_BASE + 0x20);
        e.register(OBJ_SLOT_BASE + 0x20, |_, a| a[2].into_ret());
        e.register_double(0x00aa_1a20, move |_, _| {
            (if mode == 3 { file } else { 0 }).into_ret()
        });
        let name = e.mem.alloc(0x20);
        e.mem.set_cstr(name, b"dir\\a.hlsl");
        let text = e.mem.alloc(0x10);
        e.mem.set_cstr(text, b"float4");
        vec![0x10, name, text]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_df70,
        d3d_program_cache::save_gpu_program(Ptr, u32, u32) -> bool
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00ee_9230])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        e.register(0x00ee_9230, |_, _| 1u32.into_ret());
        let name_slot = e.mem.alloc(4);
        e.mem.set_u32(name_slot, 0x7777);
        e.register_double(OBJ_SLOT_BASE + 8, move |_, _| name_slot.into_ret());
        e.register(OBJ_SLOT_BASE + 0x60, |_, _| 0x20u32.into_ret());
        e.register(OBJ_SLOT_BASE + 0x64, |_, _| 0x8800u32.into_ret());
        e.register(OBJ_SLOT_BASE + 0x20, |_, a| a[2].into_ret());
        let file = e.mem.alloc(0x10);
        e.mem.set_u32(file + 0xc, OBJ_SLOT_BASE + 0x20);
        let prog = if c.word(0) != 0 {
            let p = e.mem.alloc(8);
            e.mem.set_u32(p, OBJ_VT);
            p
        } else {
            0
        };
        vec![0x10, file, prog]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_e000,
        d3d_program_cache::load_gpu_program(Ptr, u32, u32, u32, u8) -> bool
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00ee_92d0, 0x00aa_1360, 0x00ee_6e3a])
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, c| {
        setup_world(e);
        let vs_s = e.mem.alloc(8);
        e.mem.set_cstr(vs_s, b"vs");
        let ps_s = e.mem.alloc(8);
        e.mem.set_cstr(ps_s, b"ps");
        e.mem.set_u32(0x0126_fa48, vs_s);
        e.mem.set_u32(0x0126_fa40, ps_s);
        let kind: &[u8] = match c.word(0) {
            0 => b"vs",
            1 => b"ps",
            _ => b"gs",
        };
        e.register_double(0x00ee_92d0, move |e, a| {
            e.mem.set_cstr(a[1], kind);
            1u32.into_ret()
        });
        e.register(0x00aa_1360, |e, a| {
            u32::from(e.mem.cstr(a[0]) != e.mem.cstr(a[1])).into_ret()
        });
        let buf = e.mem.alloc(8);
        e.mem.set_u32(buf, OBJ_VT);
        e.register(OBJ_SLOT_BASE + 0xc, |_, _| 0xdd00u32.into_ret());
        e.register_double(0x00ee_6e3a, move |e, a| {
            e.mem.set_u32(a[1], buf);
            0u32.into_ret()
        });
        let extra = e.mem.alloc(4);
        e.mem.set_u32(extra, 0x5454);
        e.register_double(OBJ_SLOT_BASE + 0x54, move |_, _| extra.into_ret());
        e.register(OBJ_SLOT_BASE + 0x24, |_, _| 0x5adeu32.into_ret());
        e.register(OBJ_SLOT_BASE + 0x28, |_, _| 0x5adfu32.into_ret());
        let factory = e.mem.alloc(0x1c);
        e.mem.set_u32(0x0126_fa10, factory);

        e.register(OBJ_SLOT_BASE + 0x30, |e, a| {
            if a[2] == 4 {
                e.mem.set_u32(a[1], 0x20);
            }
            a[2].into_ret()
        });
        let renderer = e.mem.alloc(8);
        e.mem.set_u32(renderer, OBJ_VT);
        e.mem.set_u32(0x0126_fa3c, renderer);
        let cache = e.mem.alloc(0x48);
        e.mem.set_u32(cache, OBJ_VT);
        let file = e.mem.alloc(0x10);
        e.mem.set_u32(file, OBJ_VT);
        e.mem.set_u32(file + 8, OBJ_SLOT_BASE + 0x30);
        let name = e.mem.alloc(4);
        e.mem.set_u32(name, 0x4e4e);
        let out = e.mem.alloc(4);
        vec![cache, file, name, out, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn d3d_program_cache_lifecycle_and_generate() {
    Diff::new(entry!(
        0x00e8_e450,
        d3d_program_cache::construct(Ptr, u32, u32, u32, u32, u32, u32, u8, u32, u8) -> Ptr
    ))
    .goes_by_address(&[0x00a6_44a0])
    .family(&SHADER)
    .goes_by_address(&[
        0x00ee_9bf0,
        0x00ee_8af0,
        0x00ee_9350,
        0x0043_8170,
        0x0043_81b0,
        0x0048_af90,
        0x00aa_1360,
        0x00ec_6bb5,
    ])
    .inputs(&[
        Input::Of(&[0, 2]),
        Input::Of(&[
            0x010a_93ec,
            0x010a_93dc,
            0x010f_0070,
            0x010f_0068,
            0x010a_93b4,
        ]),
        Input::Flag,
    ])
    .setup(|e, c| {
        let empty = setup_world(e);
        e.register_double(0x00a6_3ae0, move |e, a| {
            let blk = e.mem.alloc(4 * a[0].max(1));
            for i in 0..a[0] {
                e.mem.set_u32(blk + 4 * i, empty);
            }
            blk.into_ret()
        });
        e.register(0x00a6_44a0, |_, _| Ret::default());
        e.register(0x00ec_6bb5, |_, _| 0u32.into_ret());
        e.register(0x00ee_8af0, |_, _| 1u32.into_ret());
        e.register(0x00ee_9350, |_, _| 1u32.into_ret());
        e.register_double(0x00ee_9bf0, move |e, a| {
            e.mem.set_u32(a[0] + 0x18, empty);
            e.mem.set_u32(a[0] + 0x24, empty);
            a[0].into_ret()
        });
        e.register(0x00a5_b690, |_, a| a[0].into_ret());
        e.register(0x0043_8170, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            a[0].into_ret()
        });
        e.register(0x0043_81b0, |_, _| Ret::default());
        e.register(0x00aa_1360, |_, a| u32::from(a[0] != a[1]).into_ret());
        e.register(0x0048_af90, |e, a| (e.mem.u32(a[0]) == a[1]).into_ret());
        let this = e.mem.alloc(0x48);
        let prof_slot = e.mem.alloc(4);
        e.mem.set_u32(prof_slot, c.word(1));
        let path = make_fixed_string(e, 1, b"p");
        let dir = if c.word(2) != 0 { path } else { 0 };
        vec![this, 1, dir, c.word(0), prof_slot, path, 6, 1, 8, c.word(2)]
    })
    .goes_by_address(&[0x00a6_3ae0])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_ea20,
        d3d_program_cache::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00ee_9a60, 0x00aa_1460])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_world(e);
        e.register(0x00ee_9a60, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        let this = e.mem.alloc(0x48);
        let value = make_fixed_string(e, 2, b"p");
        e.mem.set_u32(this + 0x44, value);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_ead0,
        d3d_program_cache::program_desc_construct(Ptr) -> Ptr
    ))
    .family(&SHADER)
    .setup(|e, _| {
        setup_world(e);
        let d = e.mem.alloc(0x18);
        vec![d]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_eb10,
        d3d_program_cache::program_desc_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00aa_1460])
    .inputs(&[Input::Of(&[0, 1])])
    .goes_by_address(&[0x00a4_7600])
    .setup(|e, c| {
        setup_world(e);
        e.register(0x00a4_7600, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        let d = e.mem.alloc(0x18);
        let value = make_counted(e, 1);
        e.mem.set_u32(d + 8, value);
        vec![d, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_eb80,
        d3d_program_cache::generate_program(Ptr, u32, u32, u32) -> u32
    ))
    .goes_by_address(&[0x00a6_44a0])
    .family(&SHADER)
    .goes_by_address(&[
        0x00aa_1070,
        0x00aa_10f0,
        0x00aa_13e0,
        0x00a5_f860,
        0x00c1_d790,
        0x00ec_6bb5,
    ])
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        let empty = setup_world(e);
        let target = e.mem.alloc(4);
        e.mem.set_u32(target, 0x7474);
        e.register_double(OBJ_SLOT_BASE + 0x58, move |_, _| target.into_ret());
        e.register(OBJ_SLOT_BASE + 0x60, |_, _| 3u32.into_ret());
        e.register(OBJ_SLOT_BASE + 0x7c, |_, _| 1u32.into_ret());
        e.register_double(OBJ_SLOT_BASE + 4, move |e, _| {
            let item = e.mem.alloc(0xc);
            e.mem.set_u32(item + 4, empty);
            item.into_ret()
        });
        e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
        e.register(0x00aa_13e0, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
        e.register(0x00aa_10f0, |_, _| Ret::default());
        e.register(0x00c1_d790, |e, a| e.mem.alloc(4 * a[0].max(1)).into_ret());
        e.register(0x00a4_7600, |_, _| Ret::default());
        e.register(0x00ec_6bb5, |e, a| {
            e.mem.set_cstr(a[0], b"src");
            3u32.into_ret()
        });
        let prog = make_counted(e, 0);
        let factory = e.mem.alloc(0x1c);
        e.mem
            .set_u32(super::program_factory::FACTORY_INSTANCE, factory);
        let factory_vt = e.mem.alloc(12);
        e.mem.set_u32(factory_vt + 4, OBJ_SLOT_BASE + 0x200);
        e.mem.set_u32(factory_vt + 8, OBJ_SLOT_BASE + 8);
        for offset in [0x14, 0x18] {
            let map =
                super::program_factory::make_string_map(e, factory_vt, 1, 0, &[(b"src", prog)]);
            e.mem.set_u32(factory + offset, map);
        }
        e.register(OBJ_SLOT_BASE + 0x200, |_, _| 0u32.into_ret());
        e.register(OBJ_SLOT_BASE + 8, |e, a| {
            (e.mem.cstr(a[1]) == e.mem.cstr(a[2])).into_ret()
        });

        e.register(0x00a5_f860, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            if a[1] != 0 {
                let n = e.mem.u32(a[1] + 4).wrapping_add(1);
                e.mem.set_u32(a[1] + 4, n);
            }
            a[0].into_ret()
        });
        let key_str = make_fixed_string(e, 1, b"nm");
        e.register_double(0x00a5_b690, move |_, _| key_str.into_ret());
        let this = e.mem.alloc(0x48);
        e.mem.set_u32(this, OBJ_VT);
        let tbl = e.mem.alloc(8);
        e.mem.set_u32(this + 8, OBJ_VT);
        e.mem.set_u32(this + 0xc, 2);
        e.mem.set_u32(this + 0x10, tbl);
        e.mem.set_u8(this + 0x38, 1);
        e.mem.set_u8(this + 0x40, 1);
        let mode = c.word(0);
        match mode {
            0 => e.mem.set_u32(this + 0x3c, 0),
            1 => e.mem.set_u32(this + 0x3c, 2),
            2 => e.mem.set_u32(this + 0x3c, 1),
            _ => e.mem.set_u8(this + 0x3a, 1),
        }
        let res_obj = make_counted(e, 1);
        let res_arr = e.mem.alloc(4);
        e.mem.set_u32(res_arr, res_obj);
        let resources = e.mem.alloc(0xc);
        e.mem.set_u32(resources, res_arr);
        e.mem.set_u32(resources + 4, 1);
        e.mem.set_u32(resources + 8, 1);
        let code = e.mem.alloc(8);
        e.mem.set_cstr(code, b"code");
        vec![this, key_str, code, resources]
    })
    .goes_by_address(&[0x00a5_3c30, 0x00a4_7600])
    .run()
    .assert_same();
}
