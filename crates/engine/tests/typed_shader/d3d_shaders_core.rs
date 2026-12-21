//! Differential tests for `d3d_default_shader` (11), `d3d_geometry_group` (11),
//! `d3d_hlsl_shaders` (20), and `d3d_shader` (13) — 55 functions of `gamebryo-051`.

use super::{world, ROUNDING_BY_THREAD, VT_FN};
use crate::configure::Configure;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_core::{entry, Engine};
use engine_typed::shader::{
    d3d_default_shader, d3d_geometry_group, d3d_hlsl_shaders, d3d_shader, SHADER,
};

const INTERLOCKED_EXCHANGE: u32 = 0x00fd_f0e4;
const INTERLOCKED_INC: u32 = 0x00fd_f1c0;
const INTERLOCKED_DEC: u32 = 0x00fd_f1c4;
const EMPTY_FIXED_STRING: u32 = 0x0109_b220;
const CONSTANT_KINDS: u32 = 0x011f_5fc4;

pub(super) const OBJ_VT: u32 = 0x0e40_0000;
pub(super) const OBJ_SLOT_BASE: u32 = 0x0e41_0000;

pub(super) fn setup_base(e: &mut Engine) -> u32 {
    for page in [
        0x0109_b000u32,
        0x010a_9000,
        0x010e_e000,
        0x010e_f000,
        0x010f_0000,
        0x010f_1000,
        0x0110_1000,
        0x011a_a000,
        0x011c_5000,
        0x011b_f000,
        0x011f_4000,
        0x011f_5000,
        0x011f_6000,
        0x0126_f000,
    ] {
        e.map(page, 0x1000);
    }
    e.register(INTERLOCKED_EXCHANGE, |e, a| {
        let old = e.mem.u32(a[0]);
        e.mem.set_u32(a[0], a[1]);
        old.into_ret()
    });
    e.register(INTERLOCKED_INC, |e, a| {
        let next = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], next);
        next.into_ret()
    });
    e.register(INTERLOCKED_DEC, |e, a| {
        let next = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], next);
        next.into_ret()
    });
    let slots: Vec<u32> = (0..0x80).map(|i| OBJ_SLOT_BASE + 4 * i).collect();
    e.put_vtable(OBJ_VT, &slots);
    for &slot in &slots {
        e.register(slot, |_, _| Ret::default());
    }
    let empty_block = e.mem.alloc(0x10);
    e.mem.set_u32(empty_block, 1);
    let empty = empty_block + 8;
    e.mem.set_u32(EMPTY_FIXED_STRING, empty);
    for kind in 0..12u32 {
        e.mem.set_u32(CONSTANT_KINDS + kind * 4, kind);
    }
    empty
}

pub(super) fn make_counted(e: &mut Engine, count: u32) -> u32 {
    let o = e.mem.alloc(0x10);
    e.mem.set_u32(o, OBJ_VT);
    e.mem.set_u32(o + 4, count);
    o
}

pub(super) fn make_fixed_string(e: &mut Engine, count: u32, len: u32) -> u32 {
    let block = e.mem.alloc(0x18);
    e.mem.set_u32(block, count);
    e.mem.set_u32(block + 4, len);
    block + 8
}

pub(super) fn make_fixed_cstr(e: &mut Engine, count: u32, text: &[u8]) -> u32 {
    let block = e.mem.alloc(8 + u32::try_from(text.len()).unwrap_or(0) + 1);
    e.mem.set_u32(block, count);
    e.mem.set_cstr(block + 8, text);
    block + 8
}

#[test]
fn default_shader_lifecycle_and_pipeline() {
    Diff::new(entry!(
        0x00e7_c6b0,
        d3d_default_shader::default_shader_construct(Ptr) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00a8_f440])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let empty = setup_base(e);
        e.register(0x00a8_f440, |_, a| a[0].into_ret());
        let made = make_fixed_string(e, 1, 8);
        e.register_double(0x00a5_b690, move |_, _| made.into_ret());
        let this = e.mem.alloc(0x60);
        let old = match c.word(0) {
            0 => empty,
            1 => 0x010e_ee94,
            _ => make_fixed_string(e, 2, 4),
        };
        e.mem.set_u32(this + 8, old);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_c560,
        d3d_default_shader::default_shader_initialize(Ptr) -> bool
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00e8_0570, 0x00a2_9680])
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_base(e);
        let ok = c.word(1);
        e.register_double(0x00e8_0570, move |_, _| ok.into_ret());
        e.register(0x00a2_9680, |_, _| Ret::default());
        let this = e.mem.alloc(0x20);
        e.mem.set_u8(this + 0x10, c.word(0).to_le_bytes()[0]);
        vec![this]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_c580,
        d3d_default_shader::default_shader_post_process_pipeline(
            Ptr, u32, u32, u32, u32, u32, u32, u32
        ) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00e8_05f0])
    .setup(|e, _| {
        setup_base(e);
        e.register(0x00e8_05f0, |_, _| 0x55u32.into_ret());
        let states = e.mem.alloc(8);
        e.mem.set_u32(states, OBJ_VT);
        let this = e.mem.alloc(0x60);
        e.mem.set_u32(this + 0x1c, states);
        e.mem.set_u32(this + 0x4c, 0x123);
        vec![this, 1, 2, 3, 4, 5, 6, 7]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_c5d0,
        d3d_default_shader::default_shader_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00aa_10f0, 0x00aa_1460, 0x00a8_f490])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let empty = setup_base(e);
        for addr in [0x00aa_10f0, 0x00aa_1460, 0x00a8_f490] {
            e.register(addr, |_, _| Ret::default());
        }
        let this = e.mem.alloc(0x60);
        e.mem.set_u32(this + 8, empty);
        e.mem.set_u32(this + 0x50, 0x4444);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_c720,
        d3d_default_shader::default_shader_setup_rendering_pass(
            Ptr, u32, u32, u32, u32, u32, u32, u32
        ) -> u32
    ))
    .family(&SHADER)
    .setup(|e, _| {
        setup_base(e);
        e.register(OBJ_SLOT_BASE + 0x6c, |_, _| 0x99u32.into_ret());
        let states = e.mem.alloc(8);
        e.mem.set_u32(states, OBJ_VT);
        let lights = e.mem.alloc(0x23c);
        e.mem.set_u32(lights + 0x20, states);
        let renderer = e.mem.alloc(0x900);
        e.mem.set_u32(renderer + 0x8c8, lights);
        let obj = e.mem.alloc(0x10);
        e.mem.set_u32(obj + 8, 1);
        let arr = e.mem.alloc(4);
        e.mem.set_u32(arr, obj);
        let prop = e.mem.alloc(0x28);
        e.mem.set_u32(prop + 0x20, arr);
        let d = e.mem.alloc(0x20);
        e.mem.set_u32(d + 0x14, prop);
        let this = e.mem.alloc(0x60);
        e.mem.set_u32(this + 0x18, renderer);
        e.mem.set_u32(this + 0x1c, states);
        vec![this, 1, 2, 3, d, 5, 6, 7]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_cc10,
        d3d_default_shader::default_shader_update_pipeline(
            Ptr, u32, u32, u32, u32, u32, u32, u32
        ) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_base(e);
        let this = e.mem.alloc(0x60);
        e.mem.set_u32(this, OBJ_VT);
        let block = if c.word(0) != 0 { e.mem.alloc(0x10) } else { 0 };
        let desc = e.mem.alloc(0x20);
        let pass = e.mem.alloc(0x28);
        e.mem.set_u32(desc + 0x14, pass);
        vec![this, 1, 2, block, desc, 5, 6, 7]
    })
    .run()
    .assert_same();
}

#[test]
fn default_shader_pass_stages_and_misc() {
    Diff::new(entry!(
        0x00e7_c610,
        d3d_default_shader::set_texture_transform_matrix(Ptr, Ptr)
    ))
    .family(&SHADER)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::F32, Input::F32])
    .float_sweep(16)
    .setup(|e, c| {
        setup_base(e);
        let values = e.mem.alloc(0x18);
        for i in 0..6u32 {
            let f = if i % 2 == 0 { c.f32(0) } else { c.f32(1) };
            e.mem.set_u32(values + 4 * i, f.to_bits());
        }
        let stage = e.mem.alloc(0x68);
        let states = e.mem.alloc(0xb8);
        e.mem.set_u32(stage + 0x10, states);
        vec![values, stage]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_c790,
        d3d_default_shader::default_shader_open_pass(Ptr, u32, u32, u32, u32)
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00e7_ec00, 0x00aa_10f0])
    .inputs(&[Input::Flag, Input::Flag, Input::Of(&[1, 2])])
    .setup(|e, c| {
        setup_base(e);
        e.mem.set_u32(0x011b_f558, 8);
        e.mem.set_u32(0x011b_f55c, 4);
        let pass = e.mem.alloc(0x70);
        e.mem.set_u32(pass, OBJ_VT);
        e.mem.set_u32(pass + 0x64, c.word(2) - 1);
        if c.word(1) != 0 {
            let grp = e.mem.alloc(0x14);
            e.mem.set_u8(grp, 1);
            e.mem.set_u32(pass + 0x30, grp);
        }
        super::setup_rsg_pools(e);
        super::decal_passes::pool(e, &[pass]);
        let this = e.mem.alloc(0x60);
        vec![this, 0, 0, c.word(0), 1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_c830,
        d3d_default_shader::default_shader_add_texture_stage(Ptr, u32, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[
        0x00bc_5c20,
        0x00e7_ecd0,
        0x00e8_90c0,
        0x00ec_658f,
        0x00c1_d790,
    ])
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Flag])
    .setup(|e, c| {
        setup_base(e);
        e.mem.set_u32(0x011b_f558, 8);
        e.mem.set_u32(0x011b_f55c, 8);
        e.mem.set_u32(0x011b_f560, 8);
        e.mem.set_u32(0x0126_f734, 1);
        for addr in [0x00e8_90c0, 0x00e7_ecd0, 0x00ec_658f] {
            e.register(addr, |_, _| Ret::default());
        }
        e.register(0x00c1_d790, |e, a| e.mem.alloc(4 * a[0].max(1)).into_ret());
        let mat = e.mem.alloc(0x18);
        for i in 0..6u32 {
            e.mem.set_f32(mat + 4 * i, (i + 1) as f32 * 0.5);
        }
        e.register_double(0x00bc_5c20, move |_, _| mat.into_ret());
        let pass = e.mem.alloc(0x70);
        let stage_arr = e.mem.alloc(0x20);
        e.mem.set_u32(pass + 0x24, stage_arr);
        e.mem.set_u16(pass + 0x28, 4);
        e.mem.set_u16(pass + 0x2e, 2);
        let stage = e.mem.alloc(0x70);
        let cache = e.mem.alloc(0xb8);
        e.mem.set_u32(stage + 0x10, cache);
        e.mem.set_u32(stage + 0x60, 0);
        let pool = e.mem.alloc(0x18);
        let elements = e.mem.alloc(8);
        e.mem.set_u32(elements, stage);
        e.mem.set_u32(pool, elements);
        e.mem.set_u32(pool + 8, 1);
        e.mem.set_u32(pool + 0x10, 4);
        e.mem.set_u32(0x0126_f6cc, pool);
        let this = e.mem.alloc(0x60);
        e.mem.set_u8(this + 0x3d, c.word(1).to_le_bytes()[0]);
        e.mem.set_u32(this + 0x44, 4);
        e.mem
            .set_u32(this + 0x48, if c.word(1) != 0 { 2 } else { 0 });
        let mode = c.word(0);
        e.mem.set_u32(0x0126_f74c, if mode == 0 { 0 } else { pass });
        if mode == 1 {
            e.mem.set_u32(pass + 0x14, 8);
        }
        let map = if mode <= 2 {
            0
        } else {
            let m = e.mem.alloc(0x14);
            e.mem.set_u16(m + 4, 2 << 12);
            e.mem.set_u8(m + 5, 3);
            e.mem.set_u32(m + 8, 0x7777);
            if mode == 4 {
                e.mem.set_u32(m + 0xc, 0x8888);
            }
            m
        };
        vec![this, map, 2]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_ef40,
        d3d_default_shader::render_state_group_restore_render_states(Ptr) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_base(e);
        let rs = e.mem.alloc(0x200);
        e.mem.set_u32(rs, OBJ_VT);
        e.mem.set_u32(rs + 0x124 + 8 * 3, 0x33);
        e.mem.set_u32(rs + 0x124 + 8 * 5, 0x55);
        e.mem.set_u32(0x0126_f714, rs);
        let group = e.mem.alloc(0x18);
        if c.word(0) != 0 {
            let n2 = e.mem.alloc(0xc);
            e.mem.set_u32(n2, 5);
            let n1 = e.mem.alloc(0xc);
            e.mem.set_u32(n1, 3);
            e.mem.set_u32(n1 + 8, n2);
            e.mem.set_u32(group + 0x10, n1);
        }
        vec![group]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_8a70,
        d3d_default_shader::shader_constant_manager_scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00aa_10f0, 0x00aa_1460])
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_base(e);
        e.register(0x00aa_10f0, |_, _| Ret::default());
        e.register(0x00aa_1460, |_, _| Ret::default());
        let mgr = e.mem.alloc(0x8c);
        vec![mgr, c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn geometry_group_manager_all_eleven() {
    Diff::new(entry!(
        0x00e8_8eb0,
        d3d_geometry_group::create_manager(u32, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00aa_13e0, 0x00a7_f810])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_base(e);
        e.map(0, 0x1000);
        let ok = c.word(0) != 0;
        e.register_double(0x00aa_13e0, move |e, a| {
            if ok {
                e.mem.alloc(a[0]).into_ret()
            } else {
                0u32.into_ret()
            }
        });
        e.register(0x00a7_f810, |_, a| a[0].into_ret());
        let device = e.mem.alloc(8);
        e.mem.set_u32(device, OBJ_VT);
        vec![device, 0x77]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_8c30,
        d3d_geometry_group::destroy_group(Ptr, u32) -> bool
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_base(e);
        let mode = c.word(0);
        let empty_ret = u32::from(mode >= 2);
        e.register_double(OBJ_SLOT_BASE + 0xc, move |_, _| empty_ret.into_ret());
        let g1 = e.mem.alloc(0x10);
        let g2 = e.mem.alloc(0x10);
        e.mem.set_u32(g1, OBJ_VT);
        e.mem.set_u32(g2, OBJ_VT);
        let arr_block = e.mem.alloc(0x10);
        let arr = arr_block + 4;
        e.mem.set_u32(arr, g1);
        e.mem.set_u32(arr + 4, g2);
        let mgr = e.mem.alloc(0x20);
        e.mem.set_u32(mgr, OBJ_VT);
        e.mem.set_u32(mgr + 4, arr);
        e.mem.set_u32(mgr + 0xc, 2);
        let target = match mode {
            0 => 0,
            1 | 2 => g1,
            _ => {
                let g3 = e.mem.alloc(0x10);
                e.mem.set_u32(g3, OBJ_VT);
                g3
            }
        };
        vec![mgr, target]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_8c90,
        d3d_geometry_group::is_group_empty(Ptr, u32) -> bool
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 3])])
    .setup(|e, c| {
        setup_base(e);
        let g = e.mem.alloc(8);
        e.mem.set_u32(g + 4, c.word(0));
        vec![0, g]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_8ca0,
        d3d_geometry_group::add_object_to_group_entry(Ptr, u32, u32) -> bool
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_base(e);
        let g = e.mem.alloc(8);
        e.mem.set_u32(g, OBJ_VT);
        let obj = e.mem.alloc(0x24);
        e.mem.set_u32(obj + 0x1c, c.word(0));
        vec![0, g, obj]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_8cc0,
        d3d_geometry_group::remove_object_from_group_entry(Ptr, u32) -> bool
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_base(e);
        let g = e.mem.alloc(0x10);
        e.mem.set_u32(g, OBJ_VT);
        e.mem.set_u32(g + 4, if c.word(0) == 1 { 0 } else { 2 });
        let entry_obj = e.mem.alloc(0x10);
        e.mem.set_u32(entry_obj + 8, g);
        let obj = e.mem.alloc(0x24);
        if c.word(0) != 0 {
            e.mem.set_u32(obj + 0x1c, entry_obj);
        }
        vec![0, obj]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_8d00,
        d3d_geometry_group::remove_skin_partition_from_group(Ptr, u32) -> bool
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_base(e);
        let g = e.mem.alloc(0x10);
        e.mem.set_u32(g, OBJ_VT);
        e.mem.set_u32(g + 4, if c.word(0) == 1 { 0 } else { 1 });
        let bd = e.mem.alloc(0x10);
        e.mem.set_u32(bd + 8, g);
        let parts = e.mem.alloc(0x2c * 2);
        e.mem.set_u32(parts + 0x28, bd);
        if c.word(0) == 2 {
            e.mem.set_u32(parts + 0x2c + 0x28, bd);
        }
        let sp = e.mem.alloc(0x14);
        e.mem.set_u32(sp + 8, c.word(0));
        e.mem.set_u32(sp + 0xc, parts);
        vec![0, sp]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e8_8d60, d3d_geometry_group::destruct(Ptr)))
        .family(&SHADER)
        .goes_by_address(&[0x00aa_10f0, 0x00a7_f820])
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            setup_base(e);
            for addr in [0x00aa_10f0, 0x00a7_f820] {
                e.register(addr, |_, _| Ret::default());
            }
            let g = e.mem.alloc(8);
            e.mem.set_u32(g, OBJ_VT);
            let arr = e.mem.alloc(8);
            e.mem.set_u32(arr, g);
            let dev = e.mem.alloc(8);
            e.mem.set_u32(dev, OBJ_VT);
            let mgr = e.mem.alloc(0x20);
            e.mem.set_u32(mgr + 4, arr);
            e.mem.set_u32(mgr + 0xc, 2);
            if c.word(0) != 0 {
                e.mem.set_u32(mgr + 0x10, dev);
            }
            vec![mgr]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e8_8e40,
        d3d_geometry_group::remove_object_from_group(Ptr, u32, u32) -> bool
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        setup_base(e);
        let g = e.mem.alloc(0x10);
        e.mem.set_u32(g, OBJ_VT);
        e.mem.set_u32(g + 4, if c.word(0) == 2 { 0 } else { 1 });
        let bd = e.mem.alloc(0x10);
        e.mem.set_u32(bd + 8, g);
        let data = e.mem.alloc(0x40);
        if c.word(0) >= 1 {
            e.mem.set_u32(data + 0x34, bd);
        }
        let skin = if c.word(0) == 3 {
            let parts = e.mem.alloc(0x2c);
            e.mem.set_u32(parts + 0x28, bd);
            let sp = e.mem.alloc(0x14);
            e.mem.set_u32(sp + 8, 1);
            e.mem.set_u32(sp + 0xc, parts);
            let si = e.mem.alloc(0x14);
            e.mem.set_u32(si + 0xc, sp);
            si
        } else {
            0
        };
        vec![0, data, skin]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_8e90,
        d3d_geometry_group::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00aa_10f0, 0x00a7_f820, 0x00aa_1460])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        setup_base(e);
        for addr in [0x00aa_10f0, 0x00a7_f820, 0x00aa_1460] {
            e.register(addr, |_, _| Ret::default());
        }
        let mgr = e.mem.alloc(0x20);
        vec![mgr, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_8f10,
        d3d_geometry_group::create_group(Ptr, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00aa_13e0, 0x00aa_1070, 0x00ec_61c0])
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_base(e);
        let group = e.mem.alloc(0x20);
        let mode = c.word(1);
        let ret_group = if mode == 0 { 0 } else { group };
        e.mem.set_u32(0x0126_fa34, ret_group);
        e.mem.set_u32(0x0126_fa38, ret_group);
        e.register_double(0x00aa_13e0, move |_, a| {
            (if a[0] == 0x1c || a[0] == 0x0c {
                ret_group
            } else {
                0
            })
            .into_ret()
        });
        e.register(0x00aa_1070, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
        e.register(0x00ec_61c0, |e, a| {
            for i in 0..a[2] {
                e.mem.set_u8(a[0] + i, a[1].to_le_bytes()[0]);
            }
            a[0].into_ret()
        });
        e.register(0x00a3_11e0, |e, a| {
            let new_arr = e.mem.alloc(4 * a[1].max(1));
            e.mem.set_u32(a[0], new_arr);
            e.mem.set_u32(a[0] + 4, a[1]);
            Ret::default()
        });
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let mgr = e.mem.alloc(0x20);
        e.mem.set_u32(mgr + 0x10, dev);
        if mode == 2 {
            let arr = e.mem.alloc(8);
            e.mem.set_u32(arr, group);
            e.mem.set_u32(mgr + 4, arr);
            e.mem.set_u32(mgr + 8, 1);
            e.mem.set_u32(mgr + 0xc, 1);
        }
        vec![mgr, c.word(0)]
    })
    .goes_by_address(&[0x00a3_11e0])
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_8fa0,
        d3d_geometry_group::add_object_to_group_default(Ptr, u32, u32, u32) -> bool
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag, Input::Flag])
    .setup(|e, c| {
        setup_base(e);
        let g = e.mem.alloc(0x10);
        e.mem.set_u32(g, OBJ_VT);
        let data = e.mem.alloc(0x40);
        if c.word(1) != 0 {
            e.mem.set_u32(data + 0x34, 0x1234);
        }
        let mgr = e.mem.alloc(0x20);
        e.mem.set_u8(mgr + 0x18, c.word(0).to_le_bytes()[0]);
        vec![mgr, g, data, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn pixel_and_hlsl_shaders_all_twenty() {
    Diff::new(entry!(
        0x00e8_98c0,
        d3d_hlsl_shaders::pixel_shader_destroy_renderer_data(Ptr)
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_base(e);

        let ps = e.mem.alloc(0x38);
        let renderer = e.mem.alloc(0xb80);
        let state = make_counted(e, 1);
        e.mem.set_u32(renderer + 0x8b8, state);
        e.mem.set_u32(ps, OBJ_VT);
        e.mem.set_u32(ps + 0x24, renderer);
        e.mem.set_u32(ps + 0x2c, c.word(0));
        vec![ps]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_98d0,
        d3d_hlsl_shaders::pixel_shader_recreate_renderer_data(Ptr) -> u32
    ))
    .family(&SHADER)
    .setup(|e, _| {
        setup_base(e);

        vec![0x1000]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_98e0,
        d3d_hlsl_shaders::set_pixel_shader_constant_b(Ptr, u32, u32, u32, u32) -> bool
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 0x8000_0001])])
    .setup(|e, c| {
        setup_base(e);
        let hr = c.word(0);
        e.register_double(OBJ_SLOT_BASE + 0x1c4, move |_, _| hr.into_ret());
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let rs = e.mem.alloc(0x1100);
        e.mem.set_u32(rs + 0x10f8, dev);
        vec![rs, 2, 0x2000, 1, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_9910,
        d3d_hlsl_shaders::set_pixel_shader_constant_f(Ptr, u32, u32, u32, u32) -> bool
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 0x8000_0001])])
    .setup(|e, c| {
        setup_base(e);
        let hr = c.word(0);
        e.register_double(OBJ_SLOT_BASE + 0x1b4, move |_, _| hr.into_ret());
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let rs = e.mem.alloc(0x1100);
        e.mem.set_u32(rs + 0x10f8, dev);
        vec![rs, 3, 0x2000, 4, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_9940,
        d3d_hlsl_shaders::set_pixel_shader_constant_i(Ptr, u32, u32, u32, u32) -> bool
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 0x8000_0001])])
    .setup(|e, c| {
        setup_base(e);
        let hr = c.word(0);
        e.register_double(OBJ_SLOT_BASE + 0x1bc, move |_, _| hr.into_ret());
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let rs = e.mem.alloc(0x1100);
        e.mem.set_u32(rs + 0x10f8, dev);
        vec![rs, 4, 0x2000, 2, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_9970,
        d3d_hlsl_shaders::pixel_shader_destruct(Ptr)
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00aa_10f0])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_base(e);
        e.register(0x00aa_10f0, |_, _| Ret::default());
        let ps = e.mem.alloc(0x38);
        let renderer = e.mem.alloc(0xb80);
        let state = make_counted(e, 1);
        e.mem.set_u32(renderer + 0x8b8, state);
        e.mem.set_u32(ps + 0x24, renderer);
        e.put_vtable(0x010e_f7d4, &[OBJ_SLOT_BASE; 0x21]);
        e.mem.set_u32(ps + 0x2c, c.word(0));
        vec![ps]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_99a0,
        d3d_hlsl_shaders::pixel_shader_set_shader_constant(Ptr, u32, u32, u32) -> bool
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[1, 3, 5]), Input::Of(&[0, 2])])
    .setup(|e, c| {
        setup_base(e);
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let rs = e.mem.alloc(0x1100);
        e.mem.set_u32(rs + 0x10f8, dev);
        let ps = e.mem.alloc(0x40);
        e.mem.set_u32(ps + 0x28, rs);
        let ent = e.mem.alloc(0x38);
        e.mem.set_u32(ent + 0x14, c.word(0));
        e.mem.set_u32(ent + 0x1c, 7);
        e.mem.set_u32(ent + 0x20, c.word(1));
        e.mem.set_u32(ent + 0x30, 0x3333);
        vec![ps, ent, 0, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_9a40,
        d3d_hlsl_shaders::pixel_shader_set_shader_constant_array(Ptr, u32, u32, u32, u32, u32)
            -> bool
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[4, 8, 9])])
    .setup(|e, c| {
        setup_base(e);
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let rs = e.mem.alloc(0x1100);
        e.mem.set_u32(rs + 0x10f8, dev);
        let ps = e.mem.alloc(0x40);
        e.mem.set_u32(ps + 0x28, rs);
        let ent = e.mem.alloc(0x38);
        e.mem.set_u32(ent + 0x14, c.word(0));
        e.mem.set_u32(ent + 0x1c, 2);
        let indices = e.mem.alloc(8);
        e.mem.set_u16(indices, 1);
        e.mem.set_u16(indices + 2, 0);
        vec![ps, ent, 0x5000, 2, 4, indices]
    })
    .run()
    .assert_same();

    // HLSL Pixel Shader (6 functions)
    Diff::new(entry!(
        0x00e9_6cd0,
        d3d_hlsl_shaders::hlsl_pixel_shader_destroy_renderer_data(Ptr)
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_base(e);

        let ps = e.mem.alloc(0x48);
        if c.word(0) != 0 {
            let tbl = e.mem.alloc(8);
            e.mem.set_u32(tbl, OBJ_VT);
            e.mem.set_u32(ps + 0x38, tbl);
        }
        vec![ps]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_6d00,
        d3d_hlsl_shaders::hlsl_pixel_shader_recreate_renderer_data(Ptr) -> u32
    ))
    .family(&SHADER)
    .setup(|e, _| {
        setup_base(e);

        vec![0x1000]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_6d10,
        d3d_hlsl_shaders::hlsl_pixel_shader_get_variable_count(Ptr) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_base(e);
        let hr: u32 = if c.word(0) == 2 { 0x8000_0001 } else { 0 };
        e.register_double(OBJ_SLOT_BASE + 0x14, move |e, a| {
            e.mem.set_u32(a[1] + 8, 9);
            hr.into_ret()
        });
        let ps = e.mem.alloc(0x48);
        if c.word(0) != 0 {
            let tbl = e.mem.alloc(8);
            e.mem.set_u32(tbl, OBJ_VT);
            e.mem.set_u32(ps + 0x38, tbl);
        }
        vec![ps]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_6d40,
        d3d_hlsl_shaders::hlsl_pixel_shader_get_variable_name(Ptr, u32) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        setup_base(e);
        let mode = c.word(0);
        e.register_double(OBJ_SLOT_BASE + 0x20, move |_, _| {
            (if mode == 0 { 0u32 } else { 0x99 }).into_ret()
        });
        e.register_double(OBJ_SLOT_BASE + 0x18, move |e, a| {
            e.mem.set_u32(a[2], 0xbeef);
            if mode == 1 {
                e.mem.set_u32(a[3], 0);
            }
            0u32.into_ret()
        });
        let tbl = e.mem.alloc(8);
        e.mem.set_u32(tbl, OBJ_VT);
        let ps = e.mem.alloc(0x48);
        e.mem.set_u32(ps + 0x38, tbl);
        vec![ps, 1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_6da0,
        d3d_hlsl_shaders::hlsl_pixel_shader_set_shader_constant(Ptr, u32, u32, u32) -> bool
    ))
    .family(&SHADER)
    .goes_by_address(&[0x0043_ba10, 0x00a2_9680, 0x00ee_6dd4])
    .inputs(&[Input::Of(&[0, 1, 3, 5, 8, 11]), Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let empty = setup_base(e);
        e.register(0x00a2_9680, |_, _| Ret::default());
        e.register(0x00ee_6dd4, |_, a| a[0].into_ret());
        let made = make_fixed_string(e, 1, 4);
        e.register_double(0x0043_ba10, move |e, a| {
            e.mem.set_u32(a[0], made);
            a[0].into_ret()
        });
        let mode = c.word(1);
        e.register_double(OBJ_SLOT_BASE + 0x24, move |_, _| {
            (if mode == 0 { 0u32 } else { 0x55 }).into_ret()
        });
        e.register(OBJ_SLOT_BASE + 0x18, |e, a| {
            e.mem.set_u32(a[2] + 8, 3);
            e.mem.set_u32(a[2] + 0xc, 4);
            0u32.into_ret()
        });
        let tbl = e.mem.alloc(8);
        e.mem.set_u32(tbl, OBJ_VT);
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let rs = e.mem.alloc(0x1100);
        e.mem.set_u32(rs + 0x10f8, dev);
        let ps = e.mem.alloc(0x48);
        e.mem.set_u32(ps + 0x20, if c.word(0) == 0 { 0 } else { 1 });
        e.mem.set_u32(ps + 0x28, rs);
        e.mem.set_u32(ps + 0x38, tbl);
        let ent = e.mem.alloc(0x38);
        e.mem.set_u32(ent + 0x14, c.word(0));
        e.mem
            .set_u32(ent + 0x24, if mode == 1 { empty } else { made });
        e.mem.set_u32(ent + 0x30, 0x3000);
        e.mem.set_u8(ent + 0x35, u8::from(mode == 2));
        vec![ps, ent, 0, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_6fb0,
        d3d_hlsl_shaders::hlsl_pixel_shader_set_shader_constant_array(
            Ptr, u32, u32, u32, u32, u32
        ) -> bool
    ))
    .family(&SHADER)
    .goes_by_address(&[0x0043_ba10, 0x00a2_9680, 0x00ee_6dd4])
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let empty = setup_base(e);
        e.register(0x00a2_9680, |_, _| Ret::default());
        e.register(0x00ee_6dd4, |_, a| a[0].into_ret());
        e.register(0x0043_ba10, |_, a| a[0].into_ret());
        let mode = c.word(0);
        let hr: u32 = if mode == 3 { 0x8000_0001 } else { 0 };
        e.register_double(OBJ_SLOT_BASE + 0x1b4, move |_, _| hr.into_ret());
        let tbl = e.mem.alloc(8);
        e.mem.set_u32(tbl, OBJ_VT);
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let rs = e.mem.alloc(0x1100);
        e.mem.set_u32(rs + 0x10f8, dev);
        let ps = e.mem.alloc(0x48);
        e.mem.set_u32(ps + 0x20, if mode == 0 { 0 } else { 1 });
        e.mem.set_u32(ps + 0x28, rs);
        e.mem.set_u32(ps + 0x38, tbl);
        let ent = e.mem.alloc(0x38);
        e.mem.set_u32(ent + 0x14, if mode == 1 { 4 } else { 9 });
        e.mem.set_u32(ent + 0x1c, 2);
        e.mem.set_u32(ent + 0x24, empty);
        e.mem.set_u32(ent + 0x30, 0x4000);
        e.mem.set_u8(ent + 0x35, 1);
        let indices = if c.word(1) != 0 {
            let arr = e.mem.alloc(8);
            e.mem.set_u16(arr, 1);
            e.mem.set_u16(arr + 2, 0);
            arr
        } else {
            0
        };
        vec![ps, ent, 0, 2, 4, indices]
    })
    .run()
    .assert_same();

    // HLSL Vertex Shader (6 functions)
    Diff::new(entry!(
        0x00e9_7210,
        d3d_hlsl_shaders::hlsl_vertex_shader_destroy_renderer_data(Ptr)
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_base(e);

        let vs = e.mem.alloc(0x50);
        if c.word(0) != 0 {
            let tbl = e.mem.alloc(8);
            e.mem.set_u32(tbl, OBJ_VT);
            e.mem.set_u32(vs + 0x44, tbl);
        }
        vec![vs]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_7240,
        d3d_hlsl_shaders::hlsl_vertex_shader_recreate_renderer_data(Ptr) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| super::program_factory::setup_recreate_shader(e, c, 0x84, 0x1c))
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_7250,
        d3d_hlsl_shaders::hlsl_vertex_shader_get_variable_count(Ptr) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_base(e);
        e.register(OBJ_SLOT_BASE + 0x14, |e, a| {
            e.mem.set_u32(a[1] + 8, 5);
            0u32.into_ret()
        });
        let vs = e.mem.alloc(0x50);
        if c.word(0) != 0 {
            let tbl = e.mem.alloc(8);
            e.mem.set_u32(tbl, OBJ_VT);
            e.mem.set_u32(vs + 0x44, tbl);
        }
        vec![vs]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_7280,
        d3d_hlsl_shaders::hlsl_vertex_shader_get_variable_name(Ptr, u32) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        setup_base(e);
        let ok = c.word(0);
        e.register_double(OBJ_SLOT_BASE + 0x20, move |_, _| ok.into_ret());
        e.register(OBJ_SLOT_BASE + 0x18, |e, a| {
            e.mem.set_u32(a[2], 0xdead);
            0u32.into_ret()
        });
        let tbl = e.mem.alloc(8);
        e.mem.set_u32(tbl, OBJ_VT);
        let vs = e.mem.alloc(0x50);
        e.mem.set_u32(vs + 0x44, tbl);
        vec![vs, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_72e0,
        d3d_hlsl_shaders::hlsl_vertex_shader_set_shader_constant(Ptr, u32, u32, u32) -> bool
    ))
    .family(&SHADER)
    .goes_by_address(&[0x0043_ba10, 0x00a2_9680, 0x00ee_6dd4])
    .inputs(&[Input::Of(&[1, 3, 5, 8, 11])])
    .setup(|e, c| {
        let empty = setup_base(e);
        e.register(0x00ee_6dd4, |_, a| a[0].into_ret());
        let tbl = e.mem.alloc(8);
        e.mem.set_u32(tbl, OBJ_VT);
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let rs = e.mem.alloc(0x1100);
        e.mem.set_u32(rs + 0x10f8, dev);
        let vs = e.mem.alloc(0x50);
        e.mem.set_u32(vs + 0x20, 1);
        e.mem.set_u32(vs + 0x28, rs);
        e.mem.set_u32(vs + 0x44, tbl);
        let ent = e.mem.alloc(0x38);
        e.mem.set_u32(ent + 0x14, c.word(0));
        e.mem.set_u32(ent + 0x1c, 2);
        e.mem.set_u32(ent + 0x20, 4);
        e.mem.set_u32(ent + 0x24, empty);
        e.mem.set_u8(ent + 0x35, 1);
        vec![vs, ent, 0x3000, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e9_74f0,
        d3d_hlsl_shaders::hlsl_vertex_shader_set_shader_constant_array(
            Ptr, u32, u32, u32, u32, u32
        ) -> bool
    ))
    .family(&SHADER)
    .goes_by_address(&[0x0043_ba10, 0x00a2_9680, 0x00ee_6dd4])
    .inputs(&[Input::Of(&[0x10, 0x22]), Input::Flag, Input::Flag])
    .setup(|e, c| {
        let empty = setup_base(e);
        e.register(0x00ee_6dd4, |_, a| a[0].into_ret());
        let hr: u32 = if c.word(2) != 0 { 0x8000_0001 } else { 0 };
        e.register_double(OBJ_SLOT_BASE + 0x178, move |_, _| hr.into_ret());
        let tbl = e.mem.alloc(8);
        e.mem.set_u32(tbl, OBJ_VT);
        let dev = e.mem.alloc(8);
        e.mem.set_u32(dev, OBJ_VT);
        let rs = e.mem.alloc(0x1100);
        e.mem.set_u32(rs + 0x10f8, dev);
        let vs = e.mem.alloc(0x50);
        e.mem.set_u32(vs + 0x20, 1);
        e.mem.set_u32(vs + 0x28, rs);
        e.mem.set_u32(vs + 0x44, tbl);
        let ent = e.mem.alloc(0x38);
        e.mem.set_u32(ent + 0x10, c.word(0));
        e.mem.set_u32(ent + 0x14, 9);
        e.mem.set_u32(ent + 0x1c, 1);
        e.mem.set_u32(ent + 0x20, 8);
        e.mem.set_u32(ent + 0x24, empty);
        e.mem.set_u8(ent + 0x35, 1);
        let indices = if c.word(1) != 0 {
            let arr = e.mem.alloc(8);
            e.mem.set_u16(arr, 1);
            e.mem.set_u16(arr + 2, 0);
            arr
        } else {
            0
        };
        vec![vs, ent, 0x4000, 2, 4, indices]
    })
    .run()
    .assert_same();
}

#[test]
fn d3d_shader_lifecycle_and_setup() {
    Diff::new(entry!(0x00aa_1ac0, d3d_shader::get_field_20(Ptr) -> u32))
        .family(&SHADER)
        .setup(|e, _| {
            let p = e.mem.alloc(0x28);
            e.mem.set_u32(p + 0x20, 0x1234_5678);
            vec![p]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e7_c680, d3d_shader::get_rtti(Ptr) -> u32))
        .family(&SHADER)
        .setup(|_, _| vec![0])
        .run()
        .assert_same();

    Diff::new(entry!(0x00e8_1100, d3d_shader::sdm_init()))
        .family(&SHADER)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let empty = setup_base(e);
            let made = make_fixed_string(e, 1, 6);
            e.register_double(0x00a5_b690, move |_, _| made.into_ret());
            let old = match c.word(0) {
                0 => empty,
                1 => 0x010e_f37c,
                _ => make_fixed_string(e, 2, 3),
            };
            e.mem.set_u32(0x0126_f750, old);
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e8_0690, d3d_shader::sdm_shutdown()))
        .family(&SHADER)
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let empty = setup_base(e);
            e.register_double(0x00a5_b690, move |_, _| empty.into_ret());
            let old = if c.word(0) != 0 {
                make_fixed_string(e, 2, 4)
            } else {
                0
            };
            e.mem.set_u32(0x0126_f750, old);
            vec![]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e8_0640,
        d3d_shader::scm_extra_data_add_entry(Ptr, u32, u32, u32, u32, u8)
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1]), Input::Flag])
    .setup(|e, c| {
        setup_base(e);
        e.mem.set_u32(0x0110_1294, 16);
        let scm = e.mem.alloc(0x30);
        let arr0 = e.mem.alloc(0x20);
        let arr1 = e.mem.alloc(0x20);
        e.mem.set_u32(scm + 0x18, 1);
        e.mem.set_u32(scm + 0x1c, 0);
        e.mem.set_u32(scm + 0x24, arr0);
        e.mem.set_u32(scm + 0x28, arr1);
        vec![scm, 0x12, 0x34, c.word(0), 0xbeef, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e8_06c0, d3d_shader::destruct(Ptr)))
        .family(&SHADER)
        .goes_by_address(&[0x00a8_f490])
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            let empty = setup_base(e);
            let factory = e.mem.alloc(8);
            e.mem.set_u32(factory, OBJ_VT);
            e.mem.set_u32(0x0126_fa0c, factory);

            e.register(0x00a8_f490, |_, _| Ret::default());
            let this = e.mem.alloc(0x40);
            e.register_double(OBJ_SLOT_BASE + 0xc, move |_, _| this.into_ret());
            let name = if c.word(0) != 0 {
                make_fixed_string(e, 1, 5)
            } else {
                empty
            };
            e.mem.set_u32(this + 8, name);
            e.mem.set_u8(this + 0x20, c.word(1).to_le_bytes()[0]);
            if c.word(0) != 0 {
                let renderer = e.mem.alloc(0xb80);
                e.mem.set_u32(this + 0x18, renderer);
                let value = make_counted(e, 1);
                e.mem.set_u32(this + 0x28, value);
                let value = make_counted(e, 2);
                e.mem.set_u32(this + 0x30, value);
                let value = make_counted(e, 1);
                e.mem.set_u32(this + 0x34, value);
            }
            vec![this]
        })
        .goes_by_address(&[0x00e7_db70])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e7_c690,
        d3d_shader::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00aa_1460, 0x00a8_f490])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let empty = setup_base(e);
        for addr in [0x00a8_f490, 0x00aa_1460] {
            e.register(addr, |_, _| Ret::default());
        }
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 8, empty);
        vec![this, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_07d0,
        d3d_shader::setup_transform(Ptr, u32, u32, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .family(&SHADER)
    .goes_by_address(&[0x00e6_fe30])
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Flag])
    .setup(|e, c| {
        let w = world(e);
        e.register(0x00e6_fe30, |_, _| Ret::default());
        e.register(VT_FN + 0x2c, |_, _| Ret::default());
        let this = e.mem.alloc(0x40);
        e.mem.set_u32(this + 0x18, w.renderer);
        e.mem.set_u32(this + 0x1c, w.cache);
        let mode = c.word(0);
        if mode == 1 || mode == 3 {
            e.mem.set_u32(this + 0x38, 1);
        }
        e.mem.set_u8(w.renderer + 0x209, c.word(1).to_le_bytes()[0]);
        let bones = e.mem.alloc(0x30);
        let matrices = e.mem.alloc(0x100);
        e.mem.set_u32(bones + 0x28, matrices);
        let part = if mode >= 2 {
            let p = e.mem.alloc(0x2c);
            let indices = e.mem.alloc(0x10);
            e.mem.set_u16(indices + 2, 1);
            e.mem.set_u16(indices + 4, 2);
            e.mem.set_u16(indices + 6, 3);
            e.mem.set_u32(p + 4, indices);
            e.mem.set_u16(p + 0x20, 4);
            e.mem.set_u16(p + 0x24, 3);
            p
        } else {
            0
        };
        vec![this, 0, bones, part, 0, 0, 0, w.transform, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn d3d_shader_matrix_packers_rounding() {
    let setup_matrix_args = |e: &mut Engine, a: f32, b: f32| {
        setup_base(e);
        let rotation = e.mem.alloc(0x24);
        for i in 0..9u32 {
            let v = if i % 2 == 0 { a } else { b };
            e.mem.set_u32(rotation + 4 * i, v.to_bits());
        }
        let translation = e.mem.alloc(0x0c);
        for i in 0..3u32 {
            let v = if i == 1 { b } else { a };
            e.mem.set_u32(translation + 4 * i, v.to_bits());
        }
        let matrices = e.mem.alloc(0xa80);
        for row in 0..4u32 {
            for col in 0..3u32 {
                let v = if (row + col) % 2 == 0 { a } else { b };
                e.mem
                    .set_u32(matrices + 0xa40 + 16 * row + 4 * col, v.to_bits());
            }
        }
        let stage = e.mem.alloc(0x68);
        let states = e.mem.alloc(0xb8);
        e.mem.set_u32(stage + 0x10, states);
        vec![rotation, translation, stage, 1, matrices]
    };

    let configure = |diff: Diff| {
        diff.family(&SHADER)
            .control_words(ROUNDING_BY_THREAD)
            .inputs(&[Input::F32, Input::F32])
            .float_sweep(12)
            .setup(move |e, c| setup_matrix_args(e, c.f32(0), c.f32(1)))
    };
    Diff::new(entry!(
        0x00e8_0860,
        d3d_shader::pack_world_parallel_matrix(u32, u32, u32, u32, u32)
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e8_0c50,
        d3d_shader::pack_world_sphere_map_matrix(u32, u32, u32, u32, u32)
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e8_0de0,
        d3d_shader::pack_world_cube_map_matrix(u32, u32, u32, u32, u32)
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e8_0f70,
        d3d_shader::pack_camera_cube_map_matrix(u32, u32, u32, u32, u32)
    ))
    .with(configure)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_0a50,
        d3d_shader::pack_world_perspective_matrix(u32, u32, u32, u32, u32)
    ))
    .family(&SHADER)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 0x100, 3]), Input::F32, Input::F32])
    .float_sweep(8)
    .setup(move |e, c| {
        let args = setup_matrix_args(e, c.f32(1), c.f32(2));
        e.mem.set_u32(0x0126_f0e4, c.word(0));
        args
    })
    .run()
    .assert_same();
}
