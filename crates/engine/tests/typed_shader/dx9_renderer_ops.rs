//! Differential tests for `engine_typed::shader::dx9_renderer_ops` (gamebryo-057, 58 functions)
//! against the translations in `engine-gamebryo`.

use super::dx9_renderer::{
    init_dx9_env, init_pointer_map, install_heap, install_sync, make_renderer, map_dx9_pages,
    write_cstr, Dx9Diff, ROUNDING_BY_THREAD,
};
use super::{obj, ret, set, vtable, RETS, VT_FN};
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::{culling, draw_f, extra_data, render, scene, scene_node, shader};
use shader::dx9_renderer_ops as ops;

const LOCK_SURFACE_FN: u32 = 0x00ff_e300;
const STRETCH_RECT_FN: u32 = 0x00ff_e304;
const CLEAR_FN: u32 = 0x00ff_e308;
const RESET_DEV_FN: u32 = 0x00ff_e30c;
const CHECK_DEPTH_FN: u32 = 0x00ff_e310;
const CREATE_DEV_FN: u32 = 0x00ff_e314;
const CREATE_DEV_EX_FN: u32 = 0x00ff_e318;
const RESET_CB_FN: u32 = 0x00ff_e320;
const INDEX_LOCK_FN: u32 = 0x00ff_e324;
const PASS_NEXT_FN: u32 = 0x00ff_e328;
const GROUP_BUF_FN: u32 = 0x00ff_e32c;
const GROUP_DEPTH_FN: u32 = 0x00ff_e330;
const GROUP_FMT_FN: u32 = 0x00ff_e334;
const GROUP_W_FN: u32 = 0x00ff_e338;
const GROUP_H_FN: u32 = 0x00ff_e33c;
const RTTI_FN: u32 = 0x00ff_e340;
const PACK_CB_FN: u32 = 0x00ff_e344;
const CHECK_MS_FN: u32 = 0x00ff_e348;
const GET_CAPS_FN: u32 = 0x00ff_e34c;
const VB_LOCK_FN: u32 = 0x00ff_e350;
const CREATE_CHIP_FN: u32 = 0x00ff_e354;
const PREP_SRC_FN: u32 = 0x00ff_e358;
const SURF_DESC_FN: u32 = 0x00ff_e35c;
const SHADER_REFUSE_FN: u32 = 0x00ff_e360;
const GROUP_ADD_FN: u32 = 0x00ff_e364;

trait Dx9OpsDiff {
    fn dx9_ops(self) -> Diff;
}

impl Dx9OpsDiff for Diff {
    fn dx9_ops(self) -> Diff {
        self.dx9_common()
            .family(&culling::CULLING)
            .family(&draw_f::DRAW_F)
            .family(&extra_data::EXTRA_DATA)
            .family(&render::RENDER)
            .family(&scene::SCENE)
            .family(&scene_node::SCENE_NODE)
    }
}

fn init_ops_env(e: &mut Engine) {
    init_dx9_env(e);
    install_sync(e);
    for page in [
        0x0101_5000u32,
        0x0101_d000,
        0x0102_3000,
        0x0109_d000,
        0x0118_8000,
        0x011c_5000,
        0x011f_4000,
        0x011f_5000,
        0x0127_0000,
    ] {
        if !e.mem.is_mapped(page) {
            e.map(page, 0x1000);
        }
    }
    // Common float/double constants read by ops functions (widths matched to exe).
    e.mem.set_f64(0x0101_de30, 0.70);
    e.mem.set_f64(0x0101_1588, 0.5);
    e.mem.set_f64(0x0101_e568, 255.0);
    e.mem.set_u64(0x0102_31e8, 0x3f70_1010_2000_0000); // f64::from(1.0f32 / 255.0f32)
    e.mem.set_f32(0x0109_9378, 4294967296.0);
    e.mem.set_u32(0x0101_e2bc, 0xbf80_0000);
    e.mem.set_u32(0x0101_6410, 0x3f80_0000);
    // NiPixelData vtable deleting destructor slot used when release_reference drops to 0.
    set(e, 0x0109_dbb8, VT_FN);
}

fn obj_vt(e: &mut Engine, size: u32, slots: &[(u32, u32)]) -> u32 {
    let vt = vtable(e, slots);
    obj(e, size, vt)
}

fn set_alloc(e: &mut Engine, addr: u32, size: u32) -> u32 {
    let p = e.mem.alloc(size);
    set(e, addr, p);
    p
}

fn register_report_stubs(e: &mut Engine) {
    e.register(0x00e6_9890, |_, a| ret(a[0].wrapping_add(0x100)));
}

fn setup_init_texture_defaults(e: &mut Engine, r: u32, bits: u8) {
    let vt = vtable(e, &[]);
    if e.mem.u32(0x0126_f0d8) == 0 {
        let d3d = obj(e, 0x10, vt);
        set(e, 0x0126_f0d8, d3d);
    }
    set(e, r + 0x5c4, 0);
    set(e, r + 0x5c8, 1);
    set(e, r + 0x5d0, 0x15);
    let fmt = e.mem.alloc(0x44);
    e.mem.set_u8(fmt + 1, bits);
    e.register_double(0x00e6_dfc0, move |e, a| {
        set(e, a[1], fmt);
        ret(0)
    });
    e.register(0x00a6_22d0, |e, a| {
        set(e, a[0] + 0x10, 0x15);
        ret(0)
    });
    let str_handle = e.mem.alloc(0x10) + 8;
    set(e, str_handle - 8, 3);
    e.register_double(0x00a5_b690, move |_, _| ret(str_handle));
    let created_tex = obj(e, 0x40, vt);
    set(e, created_tex + 4, 1);
    e.register_double(0x00a5_ff10, move |_, _| ret(created_tex));
}

fn setup_reset_renderer(
    e: &mut Engine,
    r: u32,
    mode: u32,
    reset_fn: impl Fn(&mut Engine, &[u32]) -> Ret + 'static,
) {
    install_heap(e, true);
    setup_init_texture_defaults(e, r, 0x20);
    e.register_double(RESET_DEV_FN, reset_fn);
    set_alloc(e, r + 0x8c0, 0x10);
    {
        let _o = obj_vt(e, 0x10, &[]);
        set(e, r + 0x8b0, _o);
    }
    {
        let _o = obj_vt(e, 0x10, &[]);
        set(e, r + 0x8b4, _o);
    }
    let (sh_rtti, depth_rtti) = match mode {
        5 => {
            // Inherited RTTI descriptors whose base pointers (+4) chain to the target descriptors.
            let derived_sh = e.mem.alloc(8);
            set(e, derived_sh + 4, 0x0126_f5d8);
            let derived_depth = e.mem.alloc(8);
            set(e, derived_depth + 4, 0x0126_f5ac);
            (derived_sh, derived_depth)
        }
        7 => (0x0126_f5d8, 0x0126_f59c), // depth buffer does not inherit from RTTI_DEPTH_BUFFER
        _ => (0x0126_f5d8, 0x0126_f5ac),
    };
    let sh_buf = make_rtti_obj(e, 0x80, sh_rtti, &[]);
    set(e, sh_buf + 0x1c, 800);
    set(e, sh_buf + 0x20, 600);
    let depth_buf = make_rtti_obj(e, 0x20, depth_rtti, &[]);
    let color_wrap = obj_vt(e, 0x20, &[]);
    set(e, color_wrap + 0x10, sh_buf);
    let depth_wrap = if mode == 6 {
        0 // absent depth buffer
    } else {
        let w = obj_vt(e, 0x20, &[]);
        set(e, w + 0x10, depth_buf);
        w
    };
    let group = obj_vt(
        e,
        0x20,
        &[
            (0xb0, GROUP_BUF_FN),
            (0xb4, GROUP_DEPTH_FN),
            (0xcc, GROUP_FMT_FN),
        ],
    );
    e.register_double(GROUP_BUF_FN, move |_, _| ret(color_wrap));
    e.register_double(GROUP_DEPTH_FN, move |_, _| ret(depth_wrap));
    e.register_double(GROUP_FMT_FN, move |_, _| ret(depth_buf));
    set(e, group + 4, 2);
    set(e, r + 0x884, group);
    e.register(0x00e6_e630, |e, a| {
        let node = e.mem.u32(a[1]);
        let key = e.mem.u32(node + 4);
        let val = e.mem.u32(node + 8);
        let next = e.mem.u32(node);
        e.mem.set_u32(a[1], next);
        e.mem.set_u32(a[2], key);
        e.mem.set_u32(a[3], val);
        if val != 0 {
            let rc = e.mem.u32(val + 4).wrapping_add(1);
            e.mem.set_u32(val + 4, rc);
        }
        ret(0)
    });

    init_pointer_map(e, r + 0x890);
    link_map_node(e, r + 0x890, 1, group);
    init_pointer_map(e, r + 0x8cc);
    init_pointer_map(e, r + 0x8dc);
    init_pointer_map(e, r + 0x8ec);
    let tk1 = e.mem.alloc(0x40);
    set(e, tk1 + 0x3c, 7);
    let tk2 = e.mem.alloc(0x40);
    let tk3 = e.mem.alloc(0x40);
    let tk3_data = obj_vt(e, 0x10, &[]);
    link_map_node(e, r + 0x8cc, tk1, 0x10);
    link_map_node(e, r + 0x8dc, tk2, 0x20);
    link_map_node(e, r + 0x8ec, tk3, tk3_data);
    set_alloc(e, r + 0x8c8, 0x10);

    let sh = obj_vt(e, 0x10, &[]);
    let sh_node = e.mem.alloc(0x0c);
    set(e, sh_node + 8, sh);
    set(e, r + 0x90c, sh_node);

    let fns = e.mem.alloc(4);
    let datas = e.mem.alloc(4);
    set(e, fns, RESET_CB_FN);
    set(e, datas, 0x3333);
    set(e, r + 0xad8, fns);
    e.mem.set_u16(r + 0xade, 1);
    set(e, r + 0xae8, datas);
    e.register_double(RESET_CB_FN, move |_, a| {
        if (mode == 0 && a[0] == 1) || (mode == 3 && a[0] == 0) {
            ret(0)
        } else {
            ret(1)
        }
    });

    for stub in [
        0x00e8_be20u32,
        0x00e8_f6d0,
        0x00e8_cd60,
        0x00e7_cc50,
        0x00e7_cec0,
        0x00e7_cf00,
        0x00e8_b170,
    ] {
        e.register(stub, |_, _| ret(0));
    }
}

fn setup_vb_manager(e: &mut Engine, r: u32) -> u32 {
    let vt = vtable(e, &[]);
    let vb_mgr = obj(e, 0x100, vt);
    let staging = e.mem.alloc(0x1000);
    set(e, vb_mgr + 0x40, staging);
    set(e, vb_mgr + 0x44, 0x1000);
    set(e, r + 0x8bc, vb_mgr);
    vb_mgr
}

fn register_mem_mgr_stubs(e: &mut Engine, alloc_succeeds: bool) {
    e.register_double(0x00aa_3e40, move |e, a| {
        if !alloc_succeeds {
            return ret(0);
        }
        ret(e.mem.alloc(a[1].max(4)))
    });
    e.register(0x00aa_4060, |e, a| {
        let n = e.mem.u32(RETS + 0x770).wrapping_add(1);
        e.mem.set_u32(RETS + 0x770, n);
        e.mem.set_u32(RETS + 0x774, a[1]);
        ret(0)
    });
}

fn make_rtti_obj(e: &mut Engine, size: u32, rtti: u32, extra_slots: &[(u32, u32)]) -> u32 {
    let mut slots = Vec::with_capacity(extra_slots.len() + 2);
    if !extra_slots.iter().any(|&(off, _)| off == 0x08) {
        slots.push((0x08, RTTI_FN));
    }
    if !extra_slots.iter().any(|&(off, _)| off == 0x0c) {
        slots.push((0x0c, RTTI_FN));
    }
    slots.extend_from_slice(extra_slots);
    let vt = vtable(e, &slots);
    let o = obj(e, size, vt);
    // Stash the object's RTTI pointer in RETS lookup or at a known helper slot via global map.
    let slot_idx = e.mem.u32(RETS + 0x780);
    e.mem.set_u32(RETS + 0x780, slot_idx + 1);
    e.mem.set_u32(RETS + 0x790 + slot_idx * 8, o);
    e.mem.set_u32(RETS + 0x794 + slot_idx * 8, rtti);
    e.register(RTTI_FN, |e, a| {
        let count = e.mem.u32(RETS + 0x780);
        for i in 0..count {
            if e.mem.u32(RETS + 0x790 + i * 8) == a[0] {
                return ret(e.mem.u32(RETS + 0x794 + i * 8));
            }
        }
        ret(0)
    });
    o
}

fn link_map_node(e: &mut Engine, map: u32, key: u32, value: u32) {
    let buckets = e.mem.u32(map + 8);
    let node = e.mem.alloc(0x10);
    let old = e.mem.u32(buckets);
    set(e, node, old);
    set(e, node + 4, key);
    set(e, node + 8, value);
    set(e, buckets, node);
    let count = e.mem.u32(map + 0xc).wrapping_add(1);
    set(e, map + 0xc, count);
}

#[test]
fn ops_cube_map_default_shader_and_texture_defaults() {
    Diff::new(entry!(
        0x00e6_dfa0,
        ops::remove_rendered_cube_map_data(Ptr<_>, u32) -> bool
    ))
    .goes_by_address(&[0x00a6_22d0])
    .dx9_ops()
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        init_ops_env(e);
        let (r, _, _) = make_renderer(e, &[]);
        init_pointer_map(e, r + 0x8ec);
        let tex = e.mem.alloc(0x30);
        if c.word(0) != 0 {
            let vt = vtable(e, &[]);
            let data = obj(e, 0x20, vt);
            set(e, tex + 0x24, data);
        }
        vec![r, tex]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e6_e6e0, ops::set_default_shader(Ptr, u32)))
        .goes_by_address(&[0x00a6_22d0])
        .dx9_ops()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            init_ops_env(e);
            let (r, _, _) = make_renderer(e, &[]);
            let vt = vtable(e, &[]);
            let old = obj(e, 0x10, vt);
            set(e, old + 4, 1);
            let new = obj(e, 0x10, vt);
            set(e, new + 4, 1);
            match c.word(0) {
                0 => {
                    set(e, r + 0x8b4, 0);
                    vec![r, new]
                }
                1 => {
                    set(e, r + 0x8b4, old);
                    vec![r, old]
                }
                _ => {
                    set(e, r + 0x8b4, old);
                    vec![r, new]
                }
            }
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e6_ec90,
        ops::init_texture_defaults(Ptr<_>) -> u8
    ))
    .goes_by_address(&[0x00a6_22d0])
    .dx9_ops()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        init_ops_env(e);
        let (r, _, _) = make_renderer(e, &[]);
        let mode = c.word(0);
        install_heap(e, true);
        let bits = if mode == 1 { 0x10 } else { 0x20 };
        setup_init_texture_defaults(e, r, bits);
        if mode == 2 {
            let existing = obj_vt(e, 0x40, &[]);
            set(e, existing + 4, 2);
            set(e, r + 0x8fc, existing);
        }
        vec![r]
    })
    .run()
    .assert_same();
}

#[test]
fn ops_render_target_group_depth_and_clear() {
    Diff::new(entry!(
        0x00e6_ee00,
        ops::find_or_create_depth_stencil_format(Ptr<_>, u32, u32, u32) -> u32
    ))
    .goes_by_address(&[0x00a5_3c30])
    .dx9_ops()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        init_ops_env(e);
        let (r, _, _) = make_renderer(e, &[]);
        let mode = c.word(0);
        let map = r + 0xb14;
        init_pointer_map(e, map);
        let sh_buf = make_rtti_obj(e, 0x40, 0x0126_f5d8, &[]);
        set(e, sh_buf + 0x28, 0x15);
        set(e, RETS + 0xc8, sh_buf);
        let key = if mode == 2 { 0x100 } else { 0x200 };
        if mode == 2 {
            link_map_node(e, map, key, 0x5555);
        }
        e.register_double(0x00e7_bd20, move |_, _| ret(key));
        e.register_double(0x00e7_b0f0, move |_, _| ret(key));
        e.register_double(0x00e7_c500, move |_, _| {
            ret(if mode == 3 { 0 } else { 0x7777 })
        });
        e.register_double(0x00a5_3c30, move |e, a| {
            let mut node = e.mem.u32(e.mem.u32(a[0] + 8));
            while node != 0 {
                if e.mem.u32(node + 4) == a[1] {
                    e.mem.set_u32(a[2], e.mem.u32(node + 8));
                    return ret(1);
                }
                node = e.mem.u32(node);
            }
            ret(0)
        });
        set_alloc(e, r + 0x5dc, 0x20);
        vec![r, 0x15, 0x20, 1]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e6_eea0,
        ops::begin_using_render_target_group(Ptr<_>, u32, u32) -> bool
    ))
    .goes_by_address(&[0x00a5_3c30])
    .dx9_ops()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Of(&[0, 7])])
    .setup(|e, c| {
        init_ops_env(e);
        register_report_stubs(e);
        let (r, _, _) = make_renderer(e, &[]);
        let mode = c.word(0);
        if mode == 0 {
            e.mem.set_u8(r + 0x6fc, 1);
        }
        let target_vt = vtable(e, &[(0x5c, PACK_CB_FN)]);
        let target0 = obj(e, 0x20, target_vt);
        let target1 = obj(e, 0x20, target_vt);
        let depth = obj_vt(e, 0x20, &[(0x60, CHECK_DEPTH_FN)]);
        let group = obj_vt(
            e,
            0x20,
            &[
                (0xb0, GROUP_W_FN),
                (0xc8, GROUP_BUF_FN),
                (0xcc, GROUP_DEPTH_FN),
                (0x8c, GROUP_H_FN),
                (0x90, GROUP_FMT_FN),
            ],
        );
        e.register_double(GROUP_W_FN, |_, _| ret(2)); // count = 2 buffers
        e.register_double(GROUP_BUF_FN, move |_, a| {
            ret(if a[1] == 0 { target0 } else { target1 })
        });
        e.register_double(GROUP_DEPTH_FN, move |_, _| {
            ret(if mode == 4 { 0 } else { depth })
        });
        e.register_double(GROUP_H_FN, |_, _| ret(1280));
        e.register_double(GROUP_FMT_FN, |_, _| ret(720));
        e.register_double(PACK_CB_FN, move |_, a| {
            ret(if mode == 1 && a[0] == target1 { 0 } else { 1 })
        });
        e.register_double(CHECK_DEPTH_FN, move |_, _| {
            ret(if mode == 2 { 0 } else { 1 })
        });
        e.register(0x00e7_cc50, |e, a| {
            e.mem.set_u32(RETS + 0x740 + a[1] * 4, a[0]);
            ret(0)
        });
        e.register_double(0x00e7_cca0, move |_, _| ret(if mode == 5 { 0 } else { 1 }));
        // Clear path uses clear_buffer (00e6f310): map bg color and depth/stencil clear.
        e.mem.set_f32(r + 0x6c0, 0.25);
        e.mem.set_f32(r + 0x6c4, 0.5);
        e.mem.set_f32(r + 0x6c8, 0.75);
        e.mem.set_f32(r + 0x6cc, 1.0);
        e.mem.set_f32(r + 0x5e4, 1.0);
        set(e, r + 0x890, 0);
        let default_group = if mode == 3 {
            group
        } else {
            obj_vt(e, 0x20, &[(0xc8, GROUP_BUF_FN)])
        };
        set(e, r + 0x884, default_group);
        vec![r, group, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e6_f100,
        ops::validate_render_target_group(Ptr<_>, u32) -> bool
    ))
    .goes_by_address(&[0x00a5_3c30])
    .dx9_ops()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        init_ops_env(e);
        let (r, _, _) = make_renderer(e, &[]);
        let mode = c.word(0);
        let d3d = obj_vt(e, 0x10, &[(0x30, CHECK_DEPTH_FN)]);
        set(e, 0x0126_f0d8, d3d);
        set(e, r + 0x5c4, 0);
        set(e, r + 0x5c8, 1);
        set(e, r + 0x5d0, 0x15);
        set(e, r + 0x35c, 2); // caps max simultaneous render targets = 2
        e.register_double(CHECK_DEPTH_FN, move |_, _| {
            ret(if mode == 6 { 0x8876_086c } else { 0 })
        });
        let fmt_a = e.mem.alloc(0x40);
        let fmt_b = e.mem.alloc(0x40);
        set(e, fmt_a, 1);
        set(e, fmt_b, 2);
        let buf0 = obj_vt(e, 0x30, &[]);
        let buf1 = obj_vt(e, 0x30, &[]);
        let depth = obj_vt(e, 0x30, &[]);
        set(e, buf0 + 0x0c, fmt_a);
        set(e, buf0 + 0x10, if mode == 3 { 0 } else { buf0 });
        set(e, buf0 + 0x14, 0x15);
        set(e, buf1 + 0x0c, if mode == 2 { fmt_b } else { fmt_a });
        set(e, buf1 + 0x10, buf1);
        set(e, buf1 + 0x14, 0x15);
        set(e, depth + 0x10, if mode == 5 { 0 } else { depth });
        set(e, depth + 0x14, 0x4b);
        let group = obj_vt(
            e,
            0x20,
            &[
                (0xb0, GROUP_W_FN),
                (0xb4, GROUP_BUF_FN),
                (0xb8, GROUP_DEPTH_FN),
            ],
        );
        e.register_double(GROUP_W_FN, move |_, _| {
            ret(match mode {
                0 => 4, // > max (2)
                1 => 0, // 0 buffers
                _ => 2,
            })
        });
        e.register_double(GROUP_BUF_FN, move |_, a| {
            ret(if a[1] == 0 { buf0 } else { buf1 })
        });
        e.register_double(GROUP_DEPTH_FN, move |_, _| {
            ret(if mode == 4 { 0 } else { depth })
        });
        vec![r, group]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e6_f260,
        ops::match_depth_stencil_buffer(Ptr<_>, u32, u32) -> bool
    ))
    .goes_by_address(&[0x00a5_3c30])
    .dx9_ops()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5])])
    .setup(|e, c| {
        init_ops_env(e);
        let (r, _, _) = make_renderer(e, &[]);
        let mode = c.word(0);
        let d3d = obj_vt(e, 0x10, &[(0x30, CHECK_DEPTH_FN)]);
        set(e, 0x0126_f0d8, d3d);
        set(e, r + 0x5c4, 0);
        set(e, r + 0x5c8, 1);
        set(e, r + 0x5d0, 0x15);
        e.register_double(CHECK_DEPTH_FN, move |_, _| {
            ret(if mode == 4 { 0x8876_086c } else { 0 })
        });
        let color_surf = obj_vt(e, 0x10, &[(0x30, SURF_DESC_FN)]);
        let depth_surf = obj_vt(e, 0x10, &[(0x30, SURF_DESC_FN)]);
        e.register_double(SURF_DESC_FN, move |e, a| {
            let is_depth = a[0] == depth_surf;
            e.mem.set_u32(a[1], if is_depth { 0x4b } else { 0x15 });
            e.mem
                .set_u32(a[1] + 0x10, if is_depth && mode == 2 { 4 } else { 2 });
            e.mem
                .set_u32(a[1] + 0x14, if is_depth && mode == 3 { 1 } else { 0 });
            ret(0)
        });
        let color = obj_vt(e, 0x20, &[]);
        let depth = obj_vt(e, 0x20, &[]);
        set(e, color + 8, if mode == 0 { 1024 } else { 640 });
        set(e, color + 0xc, if mode == 1 { 768 } else { 480 });
        set(e, depth + 8, 640);
        set(e, depth + 0xc, 480);
        let c_data = obj_vt(e, 0x20, &[]);
        let d_data = obj_vt(e, 0x20, &[]);
        set(e, c_data + 0x14, color_surf);
        set(e, d_data + 0x14, depth_surf);
        set(e, color + 0x10, c_data);
        set(e, depth + 0x10, d_data);
        vec![r, color, depth]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e6_f310, ops::clear_buffer(Ptr<_>, u32, u32)))
        .goes_by_address(&[0x00a5_3c30])
        .dx9_ops()
        .control_words(&ROUNDING_BY_THREAD)
        .inputs(&[
            Input::Of(&[0, 1, 2, 3, 7]),
            Input::Of(&[0, 1, 2]),
            Input::Flag,
        ])
        .setup(|e, c| {
            init_ops_env(e);
            let (r, _, _) = make_renderer(e, &[(0xac, CLEAR_FN)]);
            e.register(CLEAR_FN, |e, a| {
                e.mem.set_u32(RETS + 0x750, a[1]);
                e.mem.set_u32(RETS + 0x754, a[3]);
                e.mem.set_u32(RETS + 0x758, a[4]);
                e.mem.set_u32(RETS + 0x75c, a[5]);
                ret(0)
            });
            let mode = c.word(1);
            if mode == 0 {
                e.mem.set_u8(r + 0x6fc, 1);
            }
            let depth = obj_vt(e, 0x20, &[]);
            let d_data = obj_vt(e, 0x20, &[]);
            set(e, d_data + 0x10, 0x4b);
            set(e, depth + 0x10, d_data);
            let group = obj_vt(
                e,
                0x20,
                &[
                    (0x8c, GROUP_W_FN),
                    (0x90, GROUP_H_FN),
                    (0xb8, GROUP_DEPTH_FN),
                ],
            );
            e.register_double(GROUP_W_FN, |_, _| ret(640));
            e.register_double(GROUP_H_FN, |_, _| ret(480));
            e.register_double(GROUP_DEPTH_FN, move |_, _| {
                ret(if mode == 1 { 0 } else { depth })
            });
            set(e, r + 0x888, group);
            e.register_double(0x00e7_ce10, move |_, _| ret(1));
            e.register_double(0x00e7_cdf0, move |_, _| ret(if mode == 2 { 1 } else { 0 }));
            set(e, r + 0x5e0, 0x8040_c0ff);
            e.mem.set_f32(r + 0x6c0, 0.33333334);
            e.mem.set_f32(r + 0x6c4, 0.6666667);
            e.mem.set_f32(r + 0x6c8, 0.125);
            e.mem.set_f32(r + 0x6cc, 0.875);
            e.mem.set_f32(r + 0x5e4, 0.995);
            set(e, r + 0x5e8, 5);
            let rect = if c.word(2) != 0 {
                let p = e.mem.alloc(0x10);
                e.mem.set_f32(p, 0.1);
                e.mem.set_f32(p + 4, 0.9);
                e.mem.set_f32(p + 8, 0.8);
                e.mem.set_f32(p + 0xc, 0.2);
                p
            } else {
                0
            };
            vec![r, rect, c.word(0)]
        })
        .run()
        .assert_same();
}

#[test]
fn ops_screenshot_and_copy_failures() {
    Diff::new(entry!(
        0x00e6_f4e0,
        ops::take_screenshot_pixel_data(Ptr<_>, Ptr, u32) -> u32
    ))
    .dx9_ops()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        init_ops_env(e);
        let mode = c.word(0);
        let (r, _, _) = make_renderer(e, &[]);
        install_heap(e, mode != 4);
        if mode == 0 {
            e.mem.set_u8(r + 0x6fc, 1);
        }
        let pixels_src = e.mem.alloc(0x80);
        for i in 0..32u32 {
            set(e, pixels_src + i * 4, 0x1122_0000 + i);
        }
        let surface = obj_vt(e, 0x20, &[(0x34, LOCK_SURFACE_FN)]);
        e.register_double(LOCK_SURFACE_FN, move |e, a| {
            if mode == 3 {
                return ret(0x8876_086c);
            }
            // Width is 4 * 4 = 16 bytes/row; pitch = 24 bytes so padded row advancement is observable.
            e.mem.set_u32(a[1], 24);
            e.mem.set_u32(a[1] + 4, pixels_src);
            ret(0)
        });
        let render_buf = make_rtti_obj(e, 0x20, 0x0126_f59c, &[]);
        set(e, render_buf + 0x14, surface);
        let fmt = e.mem.alloc(0x40);
        e.mem.set_u8(fmt + 1, 32); // NiPixelFormat::m_ucBitsPerPixel = 32 (4 bytes/pixel)
        let group = obj_vt(
            e,
            0x20,
            &[
                (0x8c, GROUP_W_FN),
                (0x90, GROUP_H_FN),
                (0xc8, GROUP_BUF_FN),
                (0x9c, GROUP_FMT_FN),
            ],
        );
        e.register_double(GROUP_W_FN, |_, _| ret(4));
        e.register_double(GROUP_H_FN, |_, _| ret(3));
        e.register_double(GROUP_BUF_FN, move |_, _| ret(render_buf));
        e.register_double(GROUP_FMT_FN, move |_, _| ret(fmt));
        set(e, r + 0x884, group);
        let rect = match mode {
            1 => {
                let p = e.mem.alloc(0x10);
                set(e, p, 8); // left >= width -> early return 0
                set(e, p + 4, 10);
                set(e, p + 8, 0);
                set(e, p + 0xc, 2);
                p
            }
            2 => {
                let p = e.mem.alloc(0x10);
                set(e, p, 0);
                set(e, p + 4, 2);
                set(e, p + 8, 0);
                set(e, p + 0xc, 5); // bottom >= height -> early return 0
                p
            }
            5 => {
                let p = e.mem.alloc(0x10);
                set(e, p, 1);
                set(e, p + 4, 10); // right > width -> clamp to width (4)
                set(e, p + 8, 0);
                set(e, p + 0xc, 2); // bottom < height
                p
            }
            _ => 0,
        };
        let arg_group = if mode == 6 { group } else { 0 };
        vec![r, rect, arg_group]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e6_f6e0,
        ops::fast_copy(Ptr<_>, u32, u32, Ptr, u32, u32) -> bool
    ))
    .dx9_ops()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        init_ops_env(e);
        register_report_stubs(e);
        let mode = c.word(0);
        let (r, _, _) = make_renderer(e, &[(0x88, STRETCH_RECT_FN)]);
        if mode == 0 {
            e.mem.set_u8(r + 0x6fc, 1);
        }
        e.register_double(STRETCH_RECT_FN, move |_, _| {
            ret(if mode == 4 { 0x8876_086c } else { 0 })
        });
        let fmt_a = e.mem.alloc(0x40);
        let fmt_b = e.mem.alloc(0x40);
        set(e, fmt_a, 1);
        set(e, fmt_b, 2);
        let from_data = e.mem.alloc(0x20);
        let to_data = e.mem.alloc(0x20);
        set(e, from_data + 0x0c, fmt_a);
        set(e, to_data + 0x0c, if mode == 2 { fmt_b } else { fmt_a });
        set(e, from_data + 0x14, if mode == 3 { 0 } else { 0x5001 });
        set(e, to_data + 0x14, 0x5002);
        let src = e.mem.alloc(0x20);
        let dst = e.mem.alloc(0x20);
        set(e, src + 0x10, if mode == 1 { 0 } else { from_data });
        set(e, dst + 0x10, to_data);
        let rect = if mode == 5 {
            let p = e.mem.alloc(0x10);
            set(e, p, 2);
            set(e, p + 4, 12);
            set(e, p + 8, 3);
            set(e, p + 0xc, 9);
            p
        } else {
            0
        };
        vec![r, src, dst, rect, 4, 5]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e6_f840,
        ops::copy(Ptr<_>, u32, u32, Ptr, Ptr, u32) -> bool
    ))
    .dx9_ops()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5]), Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        init_ops_env(e);
        register_report_stubs(e);
        let mode = c.word(0);
        let (r, _, _) = make_renderer(e, &[(0x88, STRETCH_RECT_FN)]);
        if mode == 0 {
            e.mem.set_u8(r + 0x6fc, 1);
        }
        e.register_double(STRETCH_RECT_FN, move |_, _| {
            ret(if mode == 3 { 0x8876_086c } else { 0 })
        });
        let from_data = e.mem.alloc(0x20);
        let to_data = e.mem.alloc(0x20);
        set(e, from_data + 0x14, if mode == 2 { 0 } else { 0x6001 });
        set(e, to_data + 0x14, 0x6002);
        let src = e.mem.alloc(0x20);
        let dst = e.mem.alloc(0x20);
        set(e, src + 0x10, if mode == 1 { 0 } else { from_data });
        set(e, dst + 0x10, to_data);
        let sr = if mode >= 4 {
            let p = e.mem.alloc(0x10);
            set(e, p, 1);
            set(e, p + 4, 5);
            set(e, p + 8, 2);
            set(e, p + 0xc, 6);
            p
        } else {
            0
        };
        let dr = if mode == 5 {
            let p = e.mem.alloc(0x10);
            set(e, p, 3);
            set(e, p + 4, 9);
            set(e, p + 8, 4);
            set(e, p + 0xc, 10);
            p
        } else {
            0
        };
        vec![r, src, dst, sr, dr, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn ops_purge_and_release_packed_geometry() {
    Diff::new(entry!(
        0x00e6_f9b0,
        ops::purge_texture_renderer_data(Ptr<_>, u32) -> bool
    ))
    .dx9_ops()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        init_ops_env(e);
        let (r, _, _) = make_renderer(e, &[]);
        let mode = c.word(0);
        let tex = match mode {
            0 => {
                // data == 0 -> immediate true
                let t = make_rtti_obj(e, 0x30, 0x011f_4a88, &[]);
                set(e, t + 0x24, 0);
                t
            }
            1 => {
                // rendered cube map with 6 faces
                let t = make_rtti_obj(e, 0x70, 0x0127_08e4, &[(8, RTTI_FN)]);
                let d = obj_vt(e, 0x20, &[]);
                set(e, t + 0x24, d);
                set(e, RETS + 0xa4, 1);
                for face in 0..6u32 {
                    let f = obj_vt(e, 0x20, &[]);
                    let inner = obj_vt(e, 0x10, &[]);
                    set(e, inner + 4, 1);
                    set(e, f + 0x10, inner);
                    set(e, t + 0x4c + 4 * face, f);
                }
                t
            }
            2 => {
                // non-cube texture with data->slot(0xa4) == 0
                let t = make_rtti_obj(e, 0x30, 0x011f_4a88, &[(8, RTTI_FN)]);
                let d = obj_vt(e, 0x20, &[]);
                set(e, t + 0x24, d);
                set(e, RETS + 0xa4, 0);
                t
            }
            _ => {
                // non-cube texture with data->slot(0xa4) != 0 -> clears tex->slot(0xa4)+0x10
                let holder = obj_vt(e, 0x20, &[]);
                let inner = obj_vt(e, 0x10, &[]);
                set(e, inner + 4, 1);
                set(e, holder + 0x10, inner);
                let t = make_rtti_obj(e, 0x30, 0x011f_4a88, &[(8, RTTI_FN), (0xa4, GROUP_BUF_FN)]);
                let d = obj_vt(e, 0x20, &[(0xa4, GROUP_W_FN)]);
                e.register_double(GROUP_W_FN, |_, _| ret(1));
                e.register_double(GROUP_BUF_FN, move |_, _| ret(holder));
                set(e, t + 0x24, d);
                t
            }
        };
        vec![r, tex]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e6_fa90,
        ops::release_packed_geometry_arrays(Ptr, Ptr, Ptr, u32)
    ))
    .dx9_ops()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
    .setup(|e, c| {
        init_ops_env(e);
        let (r, _, _) = make_renderer(e, &[]);
        install_heap(e, true);
        let mode = c.word(0);
        if mode == 6 {
            // Null geometry pointer -> immediate return.
            return vec![r, 0, 0, 0];
        }
        let rtti = match mode {
            1 => 0x011f_4a88, // RTTI_TEXTURE_A -> TEXTURE_REPLACE_TRIS
            2 => 0x011f_4a70, // RTTI_TEXTURE_B -> TEXTURE_REPLACE_STRIPS
            _ => 0x011f_5b70, // unmatched RTTI (mode 7 reaches fallthrough after both is_kind_of)
        };
        let geom = make_rtti_obj(e, 0x60, rtti, &[]);
        e.mem.set_u16(geom + 8, 4);
        e.mem.set_u16(geom + 0x0c, 0x2001);
        e.mem
            .set_u16(geom + 0x0e, if mode == 0 { 0 } else { 0x4000 });
        let a0 = e.mem.alloc(0x10);
        let a1 = e.mem.alloc(0x10);
        let a2 = e.mem.alloc(0x10);
        let a3 = e.mem.alloc(0x10);
        set(e, geom + 0x20, a0);
        set(e, geom + 0x24, a1);
        set(e, geom + 0x28, a2);
        set(e, geom + 0x2c, a3);
        e.mem.set_u8(
            geom + 0x38,
            match mode {
                1 | 7 => 0, // bits == 0 path (+ RTTI_TEXTURE_A or unmatched RTTI fallthrough)
                2 => 0x0f,  // bits != 0 (all 4 array bits) + RTTI_TEXTURE_B
                3 => 0x10,  // early return when bits & 0x10 != 0
                4 => 0x01,  // flag != 0 && bits & 0x20 == 0 -> deallocates skin+8
                5 => 0x21,  // flag != 0 && bits & 0x20 != 0 -> skips deallocate
                _ => 0,
            },
        );
        e.mem.set_u16(geom + 0x40, 6);
        e.mem.set_u16(geom + 0x44, 2);
        set(e, geom + 0x48, 0x7777);
        let skin = if mode == 4 || mode == 5 {
            let s = obj_vt(e, 0x30, &[]);
            let sd = e.mem.alloc(0x20);
            set(e, s + 0x08, sd);
            s
        } else {
            0
        };
        let flag = u32::from(mode == 4 || mode == 5);
        e.register(0x00a7_60c0, |e, a| {
            e.mem.set_u32(RETS + 0x730, a[0]);
            ret(0)
        });
        e.register(0x00a7_b6c0, |e, a| {
            e.mem.set_u32(RETS + 0x734, a[0]);
            ret(0)
        });
        vec![r, geom, skin, flag]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e7_1cc0, ops::purge_effect_object(Ptr<_>, u32)))
        .dx9_ops()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            init_ops_env(e);
            let (r, _, _) = make_renderer(e, &[]);
            set_alloc(e, r + 0x8cc, 0x20);
            e.register(0x00e8_bd40, |e, a| {
                e.mem.set_u32(RETS + 0x738, a[1]);
                ret(0)
            });
            let obj_arg = if c.word(0) != 0 {
                make_rtti_obj(e, 0x20, 0x011f_4a28, &[])
            } else {
                0
            };
            vec![r, obj_arg]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e7_1cf0,
        ops::purge_geometry_prepack_records(Ptr<_>, u32)
    ))
    .dx9_ops()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        init_ops_env(e);
        let (r, _, _) = make_renderer(e, &[]);
        install_heap(e, true);
        let map = r + 0x610;
        init_pointer_map(e, map);
        let target_geom = e.mem.alloc(0x20);
        let other_geom = e.mem.alloc(0x20);
        if c.word(0) >= 1 {
            let rec1 = e.mem.alloc(0x24);
            let rec2 = e.mem.alloc(0x24);
            let rec3 = e.mem.alloc(0x24);
            set(e, rec1, target_geom);
            set(e, rec1 + 0x20, rec2);
            set(e, rec2, other_geom);
            set(e, rec2 + 0x20, rec3);
            set(e, rec3, target_geom);
            set(e, rec3 + 0x20, 0);
            link_map_node(e, map, 0x10, rec1);
        }
        if c.word(0) == 2 {
            let only = e.mem.alloc(0x24);
            set(e, only, target_geom);
            set(e, only + 0x20, 0);
            link_map_node(e, map, 0x20, only);
        }
        vec![r, target_geom]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_1e40,
        ops::purge_skin_partition_records(Ptr<_>, u32)
    ))
    .dx9_ops()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        init_ops_env(e);
        let (r, _, _) = make_renderer(e, &[]);
        install_heap(e, true);
        let map = r + 0x610;
        init_pointer_map(e, map);
        let skin = e.mem.alloc(0x20);
        let part = e.mem.alloc(0x20);
        set(e, skin + 0x0c, part);
        if c.word(0) >= 1 {
            let rec1 = e.mem.alloc(0x24);
            let rec2 = e.mem.alloc(0x24);
            set(e, rec1 + 8, part);
            set(e, rec1 + 0x20, rec2);
            set(e, rec2 + 8, 0x9999);
            set(e, rec2 + 0x20, 0);
            link_map_node(e, map, 0x30, rec1);
        }
        if c.word(0) == 2 {
            let only = e.mem.alloc(0x24);
            set(e, only + 8, part);
            set(e, only + 0x20, 0);
            link_map_node(e, map, 0x40, only);
        }
        vec![r, skin]
    })
    .run()
    .assert_same();
}

#[test]
fn ops_render_strips_lines_batch_and_skinned() {
    Diff::new(entry!(
        0x00e7_0720,
        ops::render_strip_particles(Ptr<_>, Ptr)
    ))
    .dx9_ops()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6]), Input::Flag])
    .setup(|e, c| {
        init_ops_env(e);
        register_report_stubs(e);
        let mode = c.word(0);
        let wide = c.word(1);
        let (r, _, _) = make_renderer(e, &[]);
        setup_vb_manager(e, r);
        if mode == 0 {
            e.mem.set_u8(r + 0x6fc, 1);
        }
        let prop0 = e.mem.alloc(0x20);
        let prop2 = e.mem.alloc(0x44);
        e.mem.set_u8(prop0 + 0x18, if mode == 1 { 1 } else { 0 });
        e.mem
            .set_f32(prop2 + 0x3c, if mode == 1 { 0.0 } else { 1.0 });
        let curr_prop = e.mem.alloc(0x10);
        set(e, curr_prop, prop0);
        set(e, curr_prop + 8, prop2);
        set(e, r + 0x00c, curr_prop);

        let stream = obj_vt(e, 0x60, &[]);
        {
            let owner = obj_vt(e, 0x20, &[]);
            set(e, stream + 8, owner);
        }
        let strides = e.mem.alloc(8);
        set(e, strides, 0x24);
        set(e, stream + 0x20, 1);
        set(e, stream + 0x24, strides);
        let chip = e.mem.alloc(0x20);
        let vb = obj_vt(e, 0x10, &[(0x2c, VB_LOCK_FN)]);
        let vb_mem = e.mem.alloc(0x400);
        e.register_double(VB_LOCK_FN, move |e, a| {
            e.mem.set_u32(a[3], vb_mem);
            ret(0)
        });
        set(e, chip + 8, if mode == 3 { 0 } else { vb });
        set(e, chip + 0x0c, 0);
        set(e, chip + 0x10, 0x2000);
        set(e, chip + 0x14, 0x200);
        let chips = e.mem.alloc(4);
        set(e, chips, chip);
        set(e, stream + 0x28, chips);

        let ib = obj_vt(e, 0x20, &[(0x2c, INDEX_LOCK_FN)]);
        let ib_mem = e.mem.alloc(0x100);
        e.register_double(INDEX_LOCK_FN, move |e, a| {
            if mode == 5 {
                return ret(0x8876_086c);
            }
            e.mem.set_u32(a[3], ib_mem);
            ret(0)
        });
        if mode != 4 {
            set(e, stream + 0x34, ib);
        }

        let data = obj_vt(e, 0x70, &[]);
        e.mem.set_u16(data + 8, 2);
        e.mem.set_u16(data + 0x50, if mode == 2 { 0 } else { 2 });
        set(e, data + 0x34, stream);
        set(e, data + 0x64, wide);

        let shader = obj_vt(e, 0x20, &[]);
        let geom = obj_vt(e, 0xd0, &[]);
        set(e, geom + 0xb8, data);
        set(e, geom + 0xc0, shader);
        for i in 0..13u32 {
            e.mem.set_f32(geom + 0x68 + i * 4, 1.0 + (i as f32) * 0.25);
        }

        e.register(0x00c2_5db0, |_, a| ret(if a[1] == 0 { 2 } else { 3 }));
        e.register(0x00c2_5dd0, |_, _| ret(2));
        e.register(0x00e8_ef10, |_, _| ret(0));
        e.register(0x00e8_f040, |_, _| ret(0));
        e.register_double(0x00e8_fc50, move |_, _| ret(if mode == 4 { 0 } else { ib }));
        e.register_double(0x00e6_d3a0, move |e, a| {
            e.mem.set_u32(a[4], if mode == 6 { 0 } else { 8 });
            e.mem.set_u32(a[5], 10);
            ret(0)
        });
        set(e, RETS + 0x90, 1);
        vec![r, geom]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e7_0be0, ops::render_lines(Ptr<_>, Ptr)))
        .dx9_ops()
        .control_words(&ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4]), Input::Flag, Input::Flag])
        .setup(|e, c| {
            init_ops_env(e);
            let mode = c.word(0);
            let has_uv = c.word(1) != 0;
            let has_col = c.word(2) != 0;
            let (r, _, _) = make_renderer(e, &[]);
            setup_vb_manager(e, r);
            if mode == 0 {
                e.mem.set_u8(r + 0x6fc, 1);
            }
            let stream = obj_vt(e, 0x60, &[]);
            {
                let owner = obj_vt(e, 0x20, &[]);
                set(e, stream + 8, owner);
            }
            let strides = e.mem.alloc(8);
            set(e, strides, 0x18);
            set(e, stream + 0x20, 1);
            set(e, stream + 0x24, strides);
            let chip = e.mem.alloc(0x20);
            let vb = obj_vt(e, 0x10, &[(0x2c, VB_LOCK_FN)]);
            let vb_mem = e.mem.alloc(0x200);
            e.register_double(VB_LOCK_FN, move |e, a| {
                if mode == 4 {
                    return ret(0x8876_086c);
                }
                e.mem.set_u32(a[3], vb_mem);
                ret(0)
            });
            set(e, chip + 8, if mode == 3 { 0 } else { vb });
            set(e, chip + 0x10, 0x2000);
            set(e, chip + 0x14, 0x100);
            let chips = e.mem.alloc(4);
            set(e, chips, chip);
            set(e, stream + 0x28, chips);

            let pos = e.mem.alloc(0x30);
            let uv = e.mem.alloc(0x20);
            let col = e.mem.alloc(0x40);
            for i in 0..2u32 {
                e.mem.set_f32(pos + i * 0xc, 1.5 + i as f32);
                e.mem.set_f32(pos + i * 0xc + 4, -2.25);
                e.mem.set_f32(pos + i * 0xc + 8, 0.5);
                e.mem.set_f32(uv + i * 8, 0.25);
                e.mem.set_f32(uv + i * 8 + 4, 0.75);
                e.mem.set_f32(col + i * 0x10, 0.33333334);
                e.mem.set_f32(col + i * 0x10 + 4, 0.6666667);
                e.mem.set_f32(col + i * 0x10 + 8, 0.25);
                e.mem.set_f32(col + i * 0x10 + 0xc, 1.0);
            }
            let data = obj_vt(e, 0x60, &[]);
            e.mem.set_u16(data + 8, if mode == 1 { 0 } else { 2 });
            set(e, data + 0x20, pos);
            set(e, data + 0x28, if has_col { col } else { 0 });
            set(e, data + 0x2c, if has_uv { uv } else { 0 });
            set(e, data + 0x34, stream);
            set_alloc(e, data + 0x40, 8);

            let shader = obj_vt(e, 0x20, &[(0x94, PASS_NEXT_FN)]);
            e.register(PASS_NEXT_FN, |e, _| {
                let left = e.mem.u32(RETS + 0x768);
                if left > 0 {
                    e.mem.set_u32(RETS + 0x768, left - 1);
                    ret(1)
                } else {
                    ret(0)
                }
            });
            set(e, RETS + 0x768, 1);
            set(e, RETS + 0x90, 2);

            let geom = obj_vt(e, 0xd0, &[]);
            set(e, geom + 0xb8, data);
            set(e, geom + 0xc0, shader);
            let ib = obj_vt(e, 0x10, &[]);
            e.register_double(0x00e8_f520, move |e, a| {
                if mode == 2 {
                    e.mem.set_u32(a[3], 0);
                    return ret(0);
                }
                e.mem.set_u32(a[3], 4);
                ret(ib)
            });
            e.register(0x00e8_ef10, |_, _| ret(0));
            e.register(0x00e8_f010, |_, _| ret(0));
            vec![r, geom]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e7_11e0, ops::end_batch_render(Ptr<_>)))
        .dx9_ops()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            init_ops_env(e);
            register_report_stubs(e);
            let mode = c.word(0);
            let (r, _, _) = make_renderer(e, &[]);
            if mode == 0 {
                e.mem.set_u8(r + 0x6fc, 1);
            }
            let shader = obj_vt(e, 0x20, &[(0x54, SHADER_REFUSE_FN), (0x94, PASS_NEXT_FN)]);
            e.register_double(SHADER_REFUSE_FN, move |_, _| ret(u32::from(mode == 2)));
            e.register(PASS_NEXT_FN, |e, _| {
                let n = e.mem.u32(RETS + 0x76c);
                if n > 0 {
                    e.mem.set_u32(RETS + 0x76c, n - 1);
                    ret(1)
                } else {
                    ret(0)
                }
            });
            set(e, RETS + 0x76c, 1);
            set(e, RETS + 0x90, 2);
            set(e, r + 0x630, shader);
            set_alloc(e, r + 0x00c, 0x10);

            if mode >= 2 {
                let n1 = e.mem.alloc(0x14);
                let n2 = e.mem.alloc(0x14);
                let geom = obj_vt(e, 0xd0, &[]);
                let stream = obj_vt(e, 0x60, &[]);
                let data = obj_vt(e, 0x40, &[]);
                set(e, data + 0x34, stream);
                set(e, geom + 0xb8, data);
                let strides = e.mem.alloc(8);
                set(e, strides, 0x20);
                set(e, stream + 0x20, 1);
                set(e, stream + 0x24, strides);
                let chip = e.mem.alloc(0x20);
                {
                    let _o = obj_vt(e, 0x10, &[]);
                    set(e, chip + 8, _o);
                }
                let chips = e.mem.alloc(4);
                set(e, chips, chip);
                set(e, stream + 0x28, chips);
                set(e, stream + 0x18, 6);
                set(e, stream + 0x3c, 4);
                set(e, stream + 0x40, 2);
                set(e, stream + 0x48, 1);
                {
                    let _o = obj_vt(e, 0x10, &[]);
                    set(e, stream + 0x34, _o);
                }
                set(e, RETS + 0x6c, stream);
                set(e, n1, geom);
                set(e, n1 + 4, 0);
                set(e, n1 + 8, stream);
                set(e, n1 + 0x0c, n2);
                set(e, n2, geom);
                set(e, n2 + 4, 0);
                set(e, n2 + 8, stream);
                set(e, n2 + 0x0c, 0);
                set(e, r + 0x620, n1);
                set(e, r + 0x624, n2);
            }
            e.register(0x00e7_2480, |_, _| ret(0));
            vec![r]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e7_18a0,
        ops::render_skinned_partitions(Ptr<_>, Ptr, u32, u32, Ptr, Ptr)
    ))
    .dx9_ops()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        init_ops_env(e);
        let mode = c.word(0);
        let (r, _, _) = make_renderer(e, &[]);
        let shader = obj_vt(e, 0x20, &[(0x94, PASS_NEXT_FN)]);
        e.register(PASS_NEXT_FN, |e, _| {
            let n = e.mem.u32(RETS + 0x76c);
            if n > 0 {
                e.mem.set_u32(RETS + 0x76c, n - 1);
                ret(1)
            } else {
                ret(0)
            }
        });
        set(e, RETS + 0x76c, 1);
        set(e, RETS + 0x90, 2);
        set_alloc(e, r + 0x00c, 0x10);

        let stream = obj_vt(e, 0x60, &[]);
        let strides = e.mem.alloc(8);
        set(e, strides, 0x24);
        set(e, stream + 0x20, 1);
        set(e, stream + 0x24, strides);
        let chip = e.mem.alloc(0x20);
        {
            let _o = obj_vt(e, 0x10, &[]);
            set(e, chip + 8, _o);
        }
        let chips = e.mem.alloc(4);
        set(e, chips, chip);
        set(e, stream + 0x28, chips);
        set(e, stream + 0x18, 9);
        set(e, stream + 0x3c, 4);
        set(e, stream + 0x40, 3);
        set(e, stream + 0x48, 2);
        let lengths = e.mem.alloc(4);
        e.mem.set_u16(lengths, 3);
        e.mem.set_u16(lengths + 2, 4);
        set(e, stream + 0x4c, if mode == 3 { lengths } else { 0 });
        {
            let _o = if mode == 2 { 0 } else { obj_vt(e, 0x10, &[]) };
            set(e, stream + 0x34, _o);
        }

        let part_arr = e.mem.alloc(0x58);
        e.mem
            .set_u16(part_arr + 0x22, if mode == 3 { 1 } else { 0 });
        set(e, part_arr + 0x28, stream);
        set(e, part_arr + 0x2c + 0x28, stream);
        let part_obj = obj_vt(e, 0x10, &[]);
        set(e, part_obj + 8, if mode == 0 { 0 } else { 2 });
        set(e, part_obj + 0x0c, part_arr);
        let skin = obj_vt(e, 0x40, &[]);
        set(e, skin + 0x0c, part_obj);
        let data = obj_vt(e, 0x40, &[]);
        e.mem.set_u16(data + 0x0e, 0x4000);
        let geom = obj_vt(e, 0xd0, &[]);
        set(e, geom + 0xc0, shader);
        let xform = e.mem.alloc(0x34);
        let bound = e.mem.alloc(0x10);
        if mode == 1 {
            set(e, RETS + 0x54, 1); // shader refuses -> early return
        }
        vec![r, geom, data, skin, xform, bound]
    })
    .run()
    .assert_same();
}

#[test]
fn ops_screen_quads_and_precaching() {
    Diff::new(entry!(
        0x00e7_23a0,
        ops::build_screen_texture_quads(Ptr<_>, Ptr, u32)
    ))
    .goes_by_address(&[0x00a5_3c30])
    .dx9_ops()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3]), Input::Of(&[0, 8])])
    .setup(|e, c| {
        init_ops_env(e);
        let mode = c.word(0);
        let (r, _, _) = make_renderer(e, &[]);
        register_mem_mgr_stubs(e, true);
        install_heap(e, true);
        let stream = obj_vt(e, 0x60, &[]);
        let strides = e.mem.alloc(8);
        set(e, strides, 0x20);
        set(e, stream + 0x20, 1);
        set(e, stream + 0x24, strides);
        let chip = e.mem.alloc(0x20);
        set(e, chip + 0x14, if mode == 2 { 0x20 } else { 0x200 });
        let chips = e.mem.alloc(4);
        set(e, chips, chip);
        set(e, stream + 0x28, chips);
        e.mem.set_u8(stream + 0x14, if mode == 3 { 1 } else { 0 });
        set(e, stream + 0x34, 0x1111);

        let image = obj_vt(e, 0x20, &[(0x94, GROUP_W_FN), (0x98, GROUP_H_FN)]);
        e.register_double(GROUP_W_FN, |_, _| ret(256));
        e.register_double(GROUP_H_FN, |_, _| ret(128));
        let entry_obj = e.mem.alloc(0x10);
        set(e, entry_obj + 8, image);
        let entry_ptr = e.mem.alloc(4);
        set(e, entry_ptr, entry_obj);
        let holder = e.mem.alloc(0x28);
        set(e, holder + 0x20, entry_ptr);

        let rects = e.mem.alloc(0x38);
        // Rect 0 (normal coords) & Rect 1 (negative/wrapped i16 coords)
        e.mem.set_u16(rects, 10);
        e.mem.set_u16(rects + 2, 20);
        e.mem.set_u16(rects + 4, 32);
        e.mem.set_u16(rects + 6, 16);
        e.mem.set_u16(rects + 8, 4);
        e.mem.set_u16(rects + 0xa, 8);
        for w in 0..4u32 {
            e.mem.set_f32(rects + 0xc + w * 4, 0.25 * (w + 1) as f32);
        }
        e.mem.set_u16(rects + 0x1c, 0xfff8u16); // -8 wrapped
        e.mem.set_u16(rects + 0x1c + 2, 0xfff0u16); // -16 wrapped
        e.mem.set_u16(rects + 0x1c + 4, 16);
        e.mem.set_u16(rects + 0x1c + 6, 12);
        e.mem.set_u16(rects + 0x1c + 8, 2);
        e.mem.set_u16(rects + 0x1c + 0xa, 4);

        let tex = e.mem.alloc(0x28);
        set(e, tex + 8, rects);
        e.mem.set_u16(tex + 0x10, 2);
        set(e, tex + 0x14, holder);
        set(e, tex + 0x1c, stream);

        set_alloc(e, r + 0xa80, 0x40);
        set_alloc(e, r + 0xa84, 0x80);
        set_alloc(e, r + 0xa88, 0x40);
        e.mem.set_u16(r + 0xa8c, if mode == 0 { 16 } else { 4 });
        set_alloc(e, r + 0xa90, 0x20);
        set(e, r + 0xa94, if mode == 0 { 16 } else { 4 });

        e.register_double(0x00e8_c570, move |_, _| ret(if mode == 1 { 0 } else { 1 }));
        e.register_double(0x00e8_f200, move |e, a| {
            e.mem.set_u32(a[5], 0x30);
            ret(if mode == 0 { 0x1111 } else { 0x2222 })
        });
        e.register(0x00e8_eee0, |_, _| ret(0));
        set(e, RETS + 0x8c, 640);
        set(e, RETS + 0x90, 480);
        vec![r, tex, c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_2980,
        ops::precache_unskinned_geometry(Ptr<_>, u32, Ptr, u32, u32, u32, u32, u32, u32) -> bool
    ))
    .goes_by_address(&[0x00a5_3c30])
    .dx9_ops()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        init_ops_env(e);
        let mode = c.word(0);
        let (r, _, _) = make_renderer(e, &[]);
        install_heap(e, true);
        init_pointer_map(e, r + 0x610);
        let owner = obj_vt(e, 0x20, &[(0x18, CREATE_CHIP_FN)]);
        let c0 = e.mem.alloc(0x20);
        set(e, c0 + 4, 0x7000);
        set(e, c0 + 8, 0x7000);
        e.register_double(CREATE_CHIP_FN, move |_, _| {
            ret(if mode == 1 { 0 } else { c0 })
        });
        let stream = obj_vt(e, 0x60, &[]);
        {
            let grp = obj_vt(e, 0x20, &[(8, GROUP_ADD_FN)]);
            set(e, r + 0x8b0, grp);
            e.register_double(GROUP_ADD_FN, move |e, a| {
                set(e, a[1] + 0x34, stream);
                ret(0)
            });
        }
        set(e, stream + 8, owner);
        set(e, stream + 0x20, if mode == 0 { 1 } else { 0 });
        let strides = e.mem.alloc(8);
        set(e, stream + 0x24, strides);
        let chips = e.mem.alloc(8);
        set(e, chips, c0);
        set(e, stream + 0x28, chips);
        let obj_arg = obj_vt(e, 0x40, &[]);
        set(e, obj_arg + 0x34, stream);
        let src = obj_vt(e, 0x20, &[(0xb0, PREP_SRC_FN)]);
        e.register_double(PREP_SRC_FN, |e, a| {
            e.mem.set_u32(a[1], 0x7001);
            e.mem.set_u32(a[2], 1);
            ret(1)
        });
        e.register(0x00e8_ef10, |e, a| {
            e.mem.set_u32(a[0] + 0x20, a[1]);
            ret(0)
        });
        e.register(0x00e8_f040, |_, _| ret(0));
        let prev_rec = e.mem.alloc(0x24);
        e.register_double(0x00a5_3c30, move |e, a| {
            if mode == 3 {
                e.mem.set_u32(a[2], prev_rec);
                ret(1)
            } else {
                ret(0)
            }
        });
        vec![
            r,
            0,
            obj_arg,
            12,
            36,
            0x3000,
            if mode == 2 { 0x3100 } else { 0 },
            2,
            src,
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_2aa0,
        ops::precache_skinned_partitions(Ptr<_>, u32, u32, u32, u32, u32, u32) -> bool
    ))
    .goes_by_address(&[0x00a5_3c30])
    .dx9_ops()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(|e, c| {
        init_ops_env(e);
        let mode = c.word(0);
        let (r, _, _) = make_renderer(e, &[]);
        install_heap(e, true);
        init_pointer_map(e, r + 0x610);
        let owner = obj_vt(e, 0x20, &[(0x18, CREATE_CHIP_FN)]);
        let chip = e.mem.alloc(0x20);
        set(e, chip + 4, 0x7100);
        set(e, chip + 8, 0x7100);
        e.register_double(CREATE_CHIP_FN, move |_, _| {
            ret(if mode == 1 { 0 } else { chip })
        });
        let stream = obj_vt(e, 0x60, &[]);
        {
            let grp = obj_vt(e, 0x20, &[(8, GROUP_ADD_FN)]);
            set(e, r + 0x8b0, grp);
            e.register_double(GROUP_ADD_FN, move |e, a| {
                set(e, a[1] + 0x34, stream);
                ret(0)
            });
        }
        set(e, stream + 8, owner);
        set(e, stream + 0x20, 1);
        let strides = e.mem.alloc(8);
        set(e, stream + 0x24, strides);
        let chips = e.mem.alloc(4);
        set(e, chips, chip);
        set(e, stream + 0x28, chips);

        let part_arr = e.mem.alloc(0x58);
        set(e, part_arr + 0x28, stream);
        set(e, part_arr + 0x2c + 0x28, stream);
        let part_obj = obj_vt(e, 0x10, &[]);
        set(e, part_obj + 8, 2);
        set(e, part_obj + 0x0c, part_arr);
        set(e, stream + 0x20, if mode == 0 { 1 } else { 0 });
        let skin = obj_vt(e, 0x20, &[]);
        set(e, skin + 0x0c, part_obj);
        let obj_arg = obj_vt(e, 0x40, &[]);
        let src = obj_vt(e, 0x20, &[(0xb0, PREP_SRC_FN)]);
        e.register_double(PREP_SRC_FN, |e, a| {
            e.mem.set_u32(a[1], 0x7001);
            e.mem.set_u32(a[2], 1);
            ret(1)
        });
        e.register(0x00e8_ef10, |e, a| {
            e.mem.set_u32(a[0] + 0x20, a[1]);
            ret(0)
        });
        e.register(0x00e8_f040, |_, _| ret(0));
        e.register(0x00a5_3c30, |_, _| ret(0));
        vec![r, 0, obj_arg, skin, src, 1, 2]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_3f60,
        ops::precache_geometry(Ptr<_>, u32, u32, u32, u32) -> bool
    ))
    .goes_by_address(&[0x00a5_3c30])
    .dx9_ops()
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        init_ops_env(e);
        register_report_stubs(e);
        let mode = c.word(0);
        let (r, _, _) = make_renderer(e, &[]);
        install_heap(e, true);
        init_pointer_map(e, r + 0x610);
        // Link derived RTTI descriptors to base NiGeometry (0x011f_5b70).
        set(e, 0x011f_4a40 + 4, 0x011f_5b70);
        set(e, 0x011f_4a20 + 4, 0x011f_5b70);

        let owner = obj_vt(e, 0x20, &[(0x18, CREATE_CHIP_FN)]);
        let chip = e.mem.alloc(0x20);
        set(e, chip + 4, 0x7200);
        set(e, chip + 8, 0x7200);
        e.register_double(CREATE_CHIP_FN, move |_, _| ret(chip));
        let stream = obj_vt(e, 0x60, &[]);
        {
            let grp = obj_vt(e, 0x20, &[(8, GROUP_ADD_FN)]);
            set(e, r + 0x8b0, grp);
            e.register_double(GROUP_ADD_FN, move |e, a| {
                if mode != 3 {
                    set(e, a[1] + 0x34, stream);
                }
                ret(0)
            });
        }
        set(e, stream + 8, owner);
        set(e, stream + 0x20, 0); // start empty so !has_streams runs prepare_geometry_streams
        set_alloc(e, stream + 0x24, 8);
        let chips = e.mem.alloc(4);
        set(e, chips, chip);
        set(e, stream + 0x28, chips);

        let data = obj_vt(e, 0x60, &[]);
        set(e, data + 0x34, if mode == 3 { 0 } else { stream });
        e.mem.set_u16(data + 8, 4);
        e.mem.set_u16(data + 0x40, 12);
        e.mem.set_u16(data + 0x44, 2);
        set(e, data + 0x48, 0x8000);
        set(e, RETS + 0x90, 4);
        set(e, RETS + 0xa8, 4);

        let part_arr = e.mem.alloc(0x2c);
        e.mem.set_u16(part_arr + 0x1c, 4);
        e.mem.set_u16(part_arr + 0x1e, 2);
        set(e, part_arr + 0x28, stream);
        let part_obj = obj_vt(e, 0x10, &[]);
        set(e, part_obj + 8, 1);
        set(e, part_obj + 0x0c, part_arr);
        let skin = obj_vt(e, 0x20, &[]);
        set(e, skin + 0x0c, part_obj);

        let src = obj_vt(e, 0x20, &[(0xb0, PREP_SRC_FN)]);
        e.register_double(PREP_SRC_FN, |e, a| {
            e.mem.set_u32(a[1], 0x7001);
            e.mem.set_u32(a[2], 1);
            ret(1)
        });
        let shader = obj_vt(e, 0x20, &[(0xbc, GROUP_BUF_FN)]);
        e.register_double(GROUP_BUF_FN, move |_, _| ret(src));

        let rtti = match mode {
            1 => 0x0126_f5d8, // non-geometry RTTI -> returns false
            4 => 0x011f_4a40, // NiTriShape -> NiGeometry
            5 => 0x011f_4a20, // NiTriStrips -> NiGeometry
            _ => 0x011f_5b70, // NiGeometry
        };
        let geom = if mode == 0 {
            0
        } else {
            let g = make_rtti_obj(e, 0xd0, rtti, &[]);
            set(e, g + 8, 0x10e_e404);
            set(e, g + 0xb8, data);
            set(e, g + 0xbc, if mode == 3 { skin } else { 0 });
            set(e, g + 0xc0, if mode == 2 { 0 } else { shader });
            g
        };
        e.register(0x00e8_ef10, |e, a| {
            e.mem.set_u32(a[0] + 0x20, a[1]);
            ret(0)
        });
        e.register(0x00e8_f040, |_, _| ret(0));
        e.register(0x00a5_3c30, |_, _| ret(0));
        // Modes 3 and 5 pass source == 0 to exercise the shader->vcall(0xbc) fallback.
        let src_arg = if mode == 3 || mode == 5 { 0 } else { src };
        vec![r, geom, 1, 2, src_arg]
    })
    .translation_calls_plainly(&[0x00e7_2c20])
    .run()
    .assert_same();

    Diff::new(entry!(0x00e7_4120, ops::perform_precache(Ptr<_>)))
        .goes_by_address(&[0x00a5_3c30])
        .dx9_ops()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(|e, c| {
            init_ops_env(e);
            let mode = c.word(0);
            let (r, _, _) = make_renderer(e, &[]);
            setup_vb_manager(e, r);
            install_heap(e, true);
            let map = r + 0x610;
            init_pointer_map(e, map);

            let stream = obj_vt(e, 0x60, &[]);
            set(e, stream + 0x20, 1);
            let vb = obj_vt(e, 0x10, &[(0x2c, VB_LOCK_FN)]);
            let vb_mem = e.mem.alloc(0x200);
            e.register_double(VB_LOCK_FN, move |e, a| {
                e.mem.set_u32(a[3], vb_mem);
                ret(0)
            });
            let chip = e.mem.alloc(0x20);
            set(e, chip + 8, vb);
            set(e, chip + 0x0c, 0x10);
            set(e, chip + 0x10, 0x2000);
            set(e, chip + 0x14, 0x40);
            let chips = e.mem.alloc(4);
            set(e, chips, chip);
            set(e, stream + 0x28, chips);
            set(e, stream + 0x3c, if mode == 2 { 5 } else { 4 });
            set(e, stream + 0x40, 2);
            set(e, stream + 0x44, 2);
            set(e, stream + 0x48, 2);
            let lengths = e.mem.alloc(4);
            e.mem.set_u16(lengths, 3);
            e.mem.set_u16(lengths + 2, 4);
            set(e, stream + 0x4c, if mode == 3 { lengths } else { 0 });
            set(e, stream + 0x50, 0x8100);
            e.mem.set_u8(stream + 0x14, 1);

            let object = make_rtti_obj(e, 0x40, 0x011f_4a40, &[]);
            e.mem.set_u16(object + 0x0e, 0x4000);
            let source = obj_vt(e, 0x20, &[(0xac, PACK_CB_FN)]);
            e.register_double(PACK_CB_FN, move |_, _| ret(if mode == 1 { 1 } else { 0 }));

            let skin_obj = obj_vt(e, 0x20, &[]);
            set_alloc(e, skin_obj + 8, 0x60);
            if mode >= 1 {
                // Key = 0 path: stream == 0 exercises pack_geometry_buffer & pack_skinned natively.
                let rec_k0_a = e.mem.alloc(0x24);
                let rec_k0_b = e.mem.alloc(0x24);
                set(e, rec_k0_a, object);
                set(e, rec_k0_a + 8, 0);
                set(e, rec_k0_a + 0x0c, source);
                set(e, rec_k0_a + 0x18, 0);
                set(e, rec_k0_a + 0x1c, 0);
                set(e, rec_k0_a + 0x20, rec_k0_b);
                set(e, rec_k0_b, object);
                set(e, rec_k0_b + 4, skin_obj);
                {
                    let _o = obj_vt(e, 0x10, &[]);
                    set(e, rec_k0_b + 8, _o);
                }
                set(e, rec_k0_b + 0x0c, source);
                set(e, rec_k0_b + 0x18, 0);
                set(e, rec_k0_b + 0x1c, 0);
                set(e, rec_k0_b + 0x20, 0);
                link_map_node(e, map, 0, rec_k0_a);

                // Key != 0 path (buffer lock + pack + index buffer update).
                let rec_kn = e.mem.alloc(0x24);
                set(e, rec_kn, object);
                set(e, rec_kn + 4, if mode == 3 { skin_obj } else { 0 });
                set(e, rec_kn + 8, if mode == 3 { 0x6100 } else { 0 });
                set(e, rec_kn + 0x0c, source);
                set(e, rec_kn + 0x18, stream);
                set(e, rec_kn + 0x1c, 0);
                set(e, rec_kn + 0x20, 0);
                link_map_node(e, map, vb, rec_kn);
            }

            set(e, RETS + 0x90, 0); // real `pack_untransformed` returns immediately on 0 vertices
            e.register(0x00e8_c820, |_, _| ret(0));
            e.register(0x00e8_f200, |e, a| {
                e.mem.set_u32(a[5], 0x20);
                ret(0x8888)
            });
            e.register(0x00a7_b6c0, |_, _| ret(0));
            vec![r]
        })
        .translation_calls_plainly(&[0x00e7_1fe0])
        .run()
        .assert_same();
}

#[test]
fn ops_render_now_batch_and_shader_list() {
    Diff::new(entry!(0x00e7_44b0, ops::render_geometry_now(Ptr<_>, Ptr)))
        .dx9_ops()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            init_ops_env(e);
            let mode = c.word(0);
            let (r, _, _) = make_renderer(e, &[]);
            if mode == 0 {
                e.mem.set_u8(r + 0x6fc, 1);
            }
            // Nonzero vertex count for drawing paths (modes 2, 4 = unskinned, 3 = skinned).
            set(e, RETS + 0x90, if mode == 1 { 0 } else { 4 });

            let stream = obj_vt(e, 0x60, &[]);
            set(e, stream + 0x40, 2);
            set(e, stream + 0x48, 1);
            let shader = obj_vt(e, 0x20, &[(0x6c, GROUP_BUF_FN)]);
            e.register_double(GROUP_BUF_FN, move |_, _| ret(stream));
            set(e, RETS + 0x54, 0);
            set(e, RETS + 0x94, 0);

            let geom = obj_vt(e, 0xd0, &[]);
            if mode == 4 {
                // Null geometry bound exercises the DEFAULT_BOUND (0x011f_4288) fallback.
                set(e, 0x011f_4288, 0x4040_0000);
                set(e, 0x011f_4294, 0x40a0_0000);
            } else {
                let bound = e.mem.alloc(0x10);
                set(e, bound, 0x3f80_0000);
                set(e, bound + 0x0c, 0x4000_0000);
                set(e, geom + 0x20, bound);
            }
            let data = obj_vt(e, 0x40, &[]);
            set(e, data + 0x34, if mode == 3 { 0 } else { 0x4444 });
            let part_arr = e.mem.alloc(0x2c);
            e.mem.set_u16(part_arr + 0x1c, 4);
            set(e, part_arr + 0x28, stream);
            let part_obj = obj_vt(e, 0x10, &[]);
            set(e, part_obj + 8, 1);
            set(e, part_obj + 0x0c, part_arr);
            let skin = obj_vt(e, 0x40, &[]);
            set(e, skin + 0x0c, part_obj);
            set(e, geom + 0xb8, data);
            set(e, geom + 0xbc, if mode == 3 { skin } else { 0 });
            set(e, geom + 0xc0, shader);
            {
                let grp = obj_vt(e, 0x20, &[]);
                set(e, r + 0x8b0, grp);
            }
            e.register(0x00e7_15a0, |e, a| {
                e.mem.set_u32(RETS + 0x748, a[1]);
                e.mem.set_u32(RETS + 0x74c, a[6]);
                ret(0)
            });
            vec![r, geom]
        })
        .translation_calls_plainly(&[0x00e7_2c20])
        .run()
        .assert_same();

    Diff::new(entry!(0x00e7_4a40, ops::add_to_batch(Ptr<_>, Ptr)))
        .dx9_ops()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            init_ops_env(e);
            register_report_stubs(e);
            install_heap(e, true);
            let mode = c.word(0);
            let (r, _, _) = make_renderer(e, &[]);
            // Nonzero vertex count for batching paths (modes 2, 3, 4).
            set(e, RETS + 0x90, if mode == 1 { 0 } else { 4 });

            let shader = obj_vt(e, 0x20, &[]);
            set(e, shader + 4, 1);
            let geom = obj_vt(e, 0xd0, &[]);
            set(e, geom + 8, 0x10e_e438);
            let data = obj_vt(e, 0x40, &[]);
            set(e, data + 0x34, if mode == 3 { 0 } else { 0x4444 });
            let part_arr = e.mem.alloc(0x58);
            set(e, part_arr + 0x28, 0x5111);
            set(e, part_arr + 0x2c + 0x28, 0x5222);
            let part_obj = obj_vt(e, 0x10, &[]);
            set(e, part_obj + 8, 2);
            set(e, part_obj + 0x0c, part_arr);
            let skin = obj_vt(e, 0x20, &[]);
            set(e, skin + 0x0c, part_obj);
            set(e, geom + 0xb8, data);
            set(e, geom + 0xbc, if mode == 3 { skin } else { 0 });
            if mode == 3 || mode == 4 {
                set(e, r + 0x630, shader);
            } else if mode == 1 || mode == 2 {
                set(e, geom + 0xc0, shader);
            }
            {
                let grp = obj_vt(e, 0x20, &[]);
                set(e, r + 0x8b0, grp);
            }
            if mode == 3 || mode == 4 {
                // Seed the real batch-node free list (0x0126_f0ec).
                let free_node = e.mem.alloc(0x10);
                set(e, 0x0126_f0ec, free_node);
            }
            if mode == 4 {
                // Pre-existing batch list tail to verify append-to-tail linkage.
                let existing = e.mem.alloc(0x10);
                set(e, r + 0x640, existing);
                set(e, r + 0x644, existing);
            }
            vec![r, geom]
        })
        .translation_calls_plainly(&[0x00e7_2c20])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e7_2e50,
        ops::allocate_shader_list_node(Ptr) -> u32
    ))
    .dx9_ops()
    .setup(|e, _| {
        init_ops_env(e);
        install_heap(e, true);
        set_alloc(e, 0x011c_5f58, 0x10);
        let list = e.mem.alloc(0x10);
        vec![list]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e7_52b0, ops::register_d3d_shader(Ptr<_>, u32)))
        .dx9_ops()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            init_ops_env(e);
            install_heap(e, true);
            set_alloc(e, 0x011c_5f58, 0x10);
            let (r, _, _) = make_renderer(e, &[]);
            if c.word(0) != 0 {
                let head = e.mem.alloc(0x0c);
                set(e, head + 8, 0x1111);
                set(e, r + 0x90c, head);
                set(e, r + 0x910, head);
                set(e, r + 0x914, 1);
            }
            vec![r, 0x2222]
        })
        .run()
        .assert_same();

    let setup_detach = |e: &mut Engine, mode: u32| {
        init_ops_env(e);
        install_heap(e, true);
        e.register(0x00e8_18d0, |_, _| ret(0));
        let (r, _, _) = make_renderer(e, &[]);
        let s0 = obj_vt(e, 0x10, &[]);
        let s1 = obj_vt(e, 0x10, &[]);
        let s2 = obj_vt(e, 0x10, &[]);
        let n0 = e.mem.alloc(0x0c);
        let n1 = e.mem.alloc(0x0c);
        let n2 = e.mem.alloc(0x0c);
        set(e, n0, n1);
        set(e, n0 + 4, 0);
        set(e, n0 + 8, s0);
        set(e, n1, n2);
        set(e, n1 + 4, n0);
        set(e, n1 + 8, s1);
        set(e, n2, 0);
        set(e, n2 + 4, n1);
        set(e, n2 + 8, s2);
        set(e, r + 0x90c, n0);
        set(e, r + 0x910, n2);
        set(e, r + 0x914, 3);
        let target = match mode {
            0 => s0,                   // head
            1 => s1,                   // middle
            2 => s2,                   // tail
            _ => obj_vt(e, 0x10, &[]), // absent
        };
        vec![r, target]
    };

    Diff::new(entry!(0x00e7_5310, ops::unregister_d3d_shader(Ptr<_>, u32)))
        .dx9_ops()
        .inputs(&[Input::Of(&[0, 1, 2, 3])])
        .setup(move |e, c| setup_detach(e, c.word(0)))
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e7_5340,
        ops::purge_and_unregister_d3d_shader(Ptr<_>, u32)
    ))
    .dx9_ops()
    .inputs(&[Input::Of(&[0, 1, 2, 3])])
    .setup(move |e, c| setup_detach(e, c.word(0)))
    .run()
    .assert_same();

    Diff::new(entry!(0x00e7_5380, ops::purge_all_d3d_shaders(Ptr<_>)))
        .dx9_ops()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4])])
        .setup(|e, c| {
            init_ops_env(e);
            install_heap(e, true);
            let (r, _, _) = make_renderer(e, &[]);
            let mode = c.word(0);
            if mode >= 1 {
                let s0 = obj_vt(e, 0x10, &[]);
                let s1 = obj_vt(e, 0x10, &[]);
                let s2 = obj_vt(e, 0x10, &[]);
                let n0 = e.mem.alloc(0x0c);
                let n1 = e.mem.alloc(0x0c);
                let n2 = e.mem.alloc(0x0c);
                set(e, n0, n1);
                set(e, n0 + 4, 0);
                set(e, n0 + 8, s0);
                set(e, n1, n2);
                set(e, n1 + 4, n0);
                set(e, n1 + 8, s1);
                set(e, n2, 0);
                set(e, n2 + 4, n1);
                set(e, n2 + 8, s2);
                set(e, r + 0x90c, n0);
                set(e, r + 0x910, n2);
                set(e, r + 0x914, 3);
                e.register_double(0x00e8_18d0, move |e, a| {
                    if a[0] == s0 {
                        match mode {
                            2 => {
                                // Move s0 to tail (n1 -> n2 -> n0) so `remove_tail` runs.
                                set(e, n1, n2);
                                set(e, n1 + 4, 0);
                                set(e, n2, n0);
                                set(e, n2 + 4, n1);
                                set(e, n0, 0);
                                set(e, n0 + 4, n2);
                                set(e, r + 0x90c, n1);
                                set(e, r + 0x910, n0);
                            }
                            3 => {
                                // Move s0 to middle (n1 -> n0 -> n2) so middle unlink runs.
                                set(e, n1, n0);
                                set(e, n1 + 4, 0);
                                set(e, n0, n2);
                                set(e, n0 + 4, n1);
                                set(e, n2, 0);
                                set(e, n2 + 4, n0);
                                set(e, r + 0x90c, n1);
                                set(e, r + 0x910, n2);
                            }
                            4 => {
                                // Remove s0 during callback so `found == 0` (`continue`) runs.
                                set(e, n1 + 4, 0);
                                set(e, r + 0x90c, n1);
                                set(e, r + 0x914, 2);
                            }
                            _ => {}
                        }
                    }
                    ret(0)
                });
            }
            vec![r]
        })
        .run()
        .assert_same();
}

#[test]
fn ops_window_map_callback_arrays_and_init_reset_recreate() {
    Diff::new(entry!(
        0x00e7_2cf0,
        ops::set_window_target_group(Ptr, u32, u32)
    ))
    .goes_by_address(&[0x00a6_22d0])
    .dx9_ops()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        init_ops_env(e);
        install_sync(e);
        let map = e.mem.alloc(0x14);
        init_pointer_map(e, map);
        let vt = vtable(e, &[]);
        let old = obj(e, 0x10, vt);
        set(e, old + 4, 1);
        let new = obj(e, 0x10, vt);
        set(e, new + 4, 1);
        if c.word(0) >= 1 {
            link_map_node(e, map, 0x42, old);
        }
        vec![map, 0x42, if c.word(0) == 2 { old } else { new }]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_2df0,
        ops::reset_callback_array_delete(Ptr, u32) -> Ptr
    ))
    .goes_by_address(&[0x00a6_22d0])
    .dx9_ops()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        init_ops_env(e);
        install_heap(e, true);
        let arr = e.mem.alloc(0x10);
        set_alloc(e, arr + 4, 8);
        vec![arr, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_2e20,
        ops::lost_callback_array_delete(Ptr, u32) -> Ptr
    ))
    .goes_by_address(&[0x00a6_22d0])
    .dx9_ops()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        init_ops_env(e);
        install_heap(e, true);
        let arr = e.mem.alloc(0x10);
        set_alloc(e, arr + 4, 8);
        vec![arr, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_2e60,
        ops::initialize(
            Ptr<_>,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
            u32,
        ) -> u8
    ))
    .goes_by_address(&[0x00a6_22d0])
    .dx9_ops()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9])])
    .setup(|e, c| {
        init_ops_env(e);
        register_report_stubs(e);
        let mode = c.word(0);
        let (r, _, _) = make_renderer(e, &[]);
        install_heap(e, true);
        init_pointer_map(e, r + 0x890);

        for (addr, text) in [
            (0x010e_e20cu32, &b"bad dev"[..]),
            (0x010e_e1a0, &b"bad adp"[..]),
            (0x010e_e0e8, &b"not valid"[..]),
            (0x010e_dfac, &b"no hw"[..]),
            (0x010e_dedc, &b"no ref"[..]),
            (0x010e_d924, &b"no caps"[..]),
            (0x010e_d898, &b"no mt"[..]),
        ] {
            write_cstr(e, addr, text);
        }

        let dev_vt = vtable(e, &[(0x1c, GET_CAPS_FN)]);
        let created_dev = obj(e, 0x20, dev_vt);
        e.register_double(GET_CAPS_FN, move |e, a| {
            let caps = a[1];
            e.mem.set_u32(caps + 0x94, if mode == 6 { 1 } else { 8 });
            e.mem.set_u32(caps + 0x98, 8);
            e.mem.set_u32(caps + 0x3c, 2);
            e.mem.set_u32(caps + 0xa8, 8);
            ret(0)
        });

        let d3d = obj_vt(
            e,
            0x20,
            &[
                (0x2c, CHECK_MS_FN),
                (0x40, CREATE_DEV_FN),
                (0x50, CREATE_DEV_EX_FN),
            ],
        );
        set(e, 0x0126_f0d8, d3d);
        e.mem.set_u8(0x0126_f0d0, if mode == 7 { 1 } else { 0 });
        e.register_double(CHECK_MS_FN, |e, a| {
            e.mem.set_u32(a[6], 2);
            ret(0)
        });
        e.register_double(CREATE_DEV_FN, move |e, a| {
            if mode == 4 || mode == 9 {
                return ret(0x8876_086c);
            }
            if mode == 5 || mode == 8 {
                let tries = e.mem.u32(RETS + 0x778);
                e.mem.set_u32(RETS + 0x778, tries + 1);
                if tries == 0 {
                    if mode == 5 {
                        e.mem.set_u32(a[5] + 0xc, 1); // fewer back buffers -> retry succeeds
                    }
                    // Mode 8 leaves back buffers unchanged so initialize advances to next hardware kind.
                    return ret(0x8876_086c);
                }
            }
            e.mem.set_u32(a[6], created_dev);
            ret(0)
        });
        e.register_double(CREATE_DEV_EX_FN, move |e, a| {
            e.mem.set_u32(a[7], created_dev);
            ret(0)
        });

        let dev_desc = e.mem.alloc(0x140);
        set(e, dev_desc + 4, if mode == 2 { 0 } else { 1 });
        set(e, dev_desc + 0x18, 2);
        let adapter_desc = e.mem.alloc(0x460);
        set(e, adapter_desc + 0x44c, dev_desc);
        set(e, adapter_desc + 0x450, dev_desc);
        let sys_desc = e.mem.alloc(0x20);
        let adp_arr = e.mem.alloc(4);
        set(e, adp_arr, if mode == 1 { 0 } else { adapter_desc });
        set(e, sys_desc + 8, adp_arr);
        e.mem.set_u16(sys_desc + 0xc, 1);
        set(e, 0x0126_f0e8, sys_desc);

        e.register(0x00b6_c200, |_, _| ret(0));
        let blocks = e.mem.alloc(0x40);
        set(e, blocks + 0x30, 1);
        e.register_double(0x00e7_d6b0, move |e, a| {
            e.mem.set_u32(a[2], 0x9100);
            ret(blocks)
        });
        e.register(0x00e7_d850, |e, a| {
            e.mem.set_u32(a[1], 0x9200);
            ret(0)
        });
        let fmt_buf = e.mem.alloc(0x20);
        set(e, fmt_buf + 0xc, 0x15);
        let rtg = obj_vt(e, 0x20, &[(0x9c, GROUP_FMT_FN)]);
        e.register_double(GROUP_FMT_FN, move |_, _| ret(fmt_buf));
        e.register_double(0x00ee_8710, move |_, _| ret(rtg));
        e.register(0x00b6_aed0, |e, a| {
            e.mem.set_u32(a[0], a[1]);
            ret(a[0])
        });
        setup_init_texture_defaults(e, r, 0x20);
        let rstate = obj_vt(e, 0x20, &[]);
        e.register_double(0x00e9_1590, move |_, _| ret(rstate));
        e.register(0x00e8_1940, |_, _| ret(0));
        e.register(0x00e8_d0e0, |_, a| ret(a[0]));
        e.register(0x00e8_fb20, |_, a| ret(a[0]));
        e.register(0x00e9_0a80, |_, a| ret(a[0]));
        let ggm = obj_vt(e, 0x20, &[]);
        e.register_double(0x00e8_8eb0, move |_, _| ret(ggm));
        e.register(0x00e8_8c20, |_, _| ret(0));
        e.register(0x00e8_bae0, |_, a| ret(a[0]));
        e.register(0x00a9_fff0, |_, _| ret(0));
        let def_sh = obj_vt(e, 0x40, &[]);
        e.register_double(0x00e9_09e0, move |_, _| ret(def_sh));

        let dev_kind = match mode {
            0 => 99, // invalid device kind
            4 => 4,  // reference device fails immediately
            _ => 1,
        };
        let width = if mode == 7 { 1280 } else { 800 };
        let height = if mode == 7 { 720 } else { 600 };
        vec![
            r, width, height, 0x60, 0x101, 0x102, 0, dev_kind, 2, 0x4b, 1, 2, 0, 2, 60,
        ]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e7_36b0, ops::reset_device(Ptr<_>) -> bool))
        .goes_by_address(&[0x00a6_22d0])
        .dx9_ops()
        .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6, 7])])
        .setup(|e, c| {
            init_ops_env(e);
            register_report_stubs(e);
            let mode = c.word(0);
            let (r, _, _) = make_renderer(e, &[(0x40, RESET_DEV_FN)]);
            setup_reset_renderer(e, r, mode, move |_, _| {
                ret(if mode == 1 { 0x8876_086c } else { 0 })
            });
            vec![r]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e7_3eb0, ops::recreate(Ptr<_>, u32, u32) -> u32))
        .goes_by_address(&[0x00a6_22d0])
        .dx9_ops()
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            init_ops_env(e);
            register_report_stubs(e);
            let mode = c.word(0);
            let (r, _, _) = make_renderer(e, &[(0x40, RESET_DEV_FN)]);
            setup_reset_renderer(e, r, 4, move |e, _| {
                let tries = e.mem.u32(RETS + 0x77c);
                e.mem.set_u32(RETS + 0x77c, tries + 1);
                ret(match mode {
                    0 => 0,
                    1 => {
                        if tries == 0 {
                            0x8876_086c
                        } else {
                            0
                        }
                    }
                    _ => 0x8876_086c,
                })
            });
            vec![r, 1280, 720]
        })
        .run()
        .assert_same();
}

#[test]
fn ops_getters_setters_colors_delete_and_adapter_helpers() {
    Diff::new(entry!(0x00e7_57b0, ops::renderer_rtti(Ptr<_>) -> u32))
        .dx9_ops()
        .setup(|e, _| {
            let (r, _, _) = make_renderer(e, &[]);
            vec![r]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e7_57c0, ops::is_widescreen_aspect(Ptr<_>) -> u8))
        .dx9_ops()
        .inputs(&[Input::Flag])
        .setup(|e, c| {
            let (r, _, _) = make_renderer(e, &[]);
            e.mem.set_u8(r + 0xad0, c.word(0) as u8);
            vec![r]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e7_57d0, ops::renderer_flags(Ptr<_>) -> u32))
        .dx9_ops()
        .setup(|e, _| {
            let (r, _, _) = make_renderer(e, &[]);
            set(e, r + 0x5ec, 0xabcd_1234);
            vec![r]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e7_57e0,
        ops::render_state_cull_side(Ptr<_>) -> u32
    ))
    .dx9_ops()
    .setup(|e, _| {
        let (r, _, _) = make_renderer(e, &[]);
        set(e, RETS + 0x4c, 3);
        vec![r]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_57f0,
        ops::render_state_set_slot_50(Ptr<_>, u32) -> bool
    ))
    .dx9_ops()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let (r, _, _) = make_renderer(e, &[]);
        vec![r, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_5810,
        ops::current_render_target_group(Ptr<_>) -> u32
    ))
    .dx9_ops()
    .setup(|e, _| {
        let (r, _, _) = make_renderer(e, &[]);
        vec![r]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e7_5820, ops::set_depth_clear(Ptr<_>, f32)))
        .dx9_ops()
        .control_words(&ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[
            0x0000_0000,
            0x3f80_0000,
            0x7f80_0001,
            0xbf00_0000,
        ])])
        .setup(|e, c| {
            let (r, _, _) = make_renderer(e, &[]);
            vec![r, c.word(0)]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e7_5830, ops::depth_clear(Ptr<_>) -> f64))
        .dx9_ops()
        .control_words(&ROUNDING_BY_THREAD)
        .inputs(&[Input::Of(&[0x3f80_0000, 0x3e99_999a, 0x7f80_0001])])
        .setup(|e, c| {
            let (r, _, _) = make_renderer(e, &[]);
            set(e, r + 0x5e4, c.word(0));
            vec![r]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e7_5840,
        ops::set_background_color_rgb(Ptr<_>, Ptr)
    ))
    .dx9_ops()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        0x0000_0000,
        0x3eaaaaab,
        0x3f80_0000,
        0x3f4ccccd,
    ])])
    .setup(|e, c| {
        init_ops_env(e);
        let (r, _, _) = make_renderer(e, &[]);
        let col = e.mem.alloc(0x10);
        set(e, col, c.word(0));
        set(e, col + 4, 0x3f00_0000);
        set(e, col + 8, 0x3e4c_cccd);
        vec![r, col]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_58f0,
        ops::set_background_color_rgba(Ptr<_>, Ptr)
    ))
    .dx9_ops()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[
        0x0000_0000,
        0x3eaaaaab,
        0x3f80_0000,
        0x3f4ccccd,
    ])])
    .setup(|e, c| {
        init_ops_env(e);
        let (r, _, _) = make_renderer(e, &[]);
        let col = e.mem.alloc(0x10);
        set(e, col, c.word(0));
        set(e, col + 4, 0x3f00_0000);
        set(e, col + 8, 0x3e4c_cccd);
        set(e, col + 0xc, 0x3f33_3333);
        vec![r, col]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_59c0,
        ops::get_background_color_rgba(Ptr<_>, Ptr)
    ))
    .dx9_ops()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0x0000_0000, 0x8040_c0ff, 0xffff_ffff])])
    .setup(|e, c| {
        init_ops_env(e);
        let (r, _, _) = make_renderer(e, &[]);
        set(e, r + 0x5e0, c.word(0));
        let out = e.mem.alloc(0x10);
        vec![r, out]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e7_5a20, ops::set_stencil_clear(Ptr<_>, u32)))
        .dx9_ops()
        .setup(|e, _| {
            let (r, _, _) = make_renderer(e, &[]);
            vec![r, 0x7f]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e7_5a30, ops::stencil_clear(Ptr<_>) -> u32))
        .dx9_ops()
        .setup(|e, _| {
            let (r, _, _) = make_renderer(e, &[]);
            set(e, r + 0x5e8, 0x5a);
            vec![r]
        })
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e7_5a40,
        ops::render_state_get_float_38(Ptr<_>) -> f64
    ))
    .dx9_ops()
    .control_words(&ROUNDING_BY_THREAD)
    .setup(|e, _| {
        let (r, _, _) = make_renderer(e, &[]);
        set(e, RETS + 0x38, 0x3f40_0000);
        vec![r]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_5a50,
        ops::render_state_set_float_40(Ptr<_>, f32) -> u32
    ))
    .dx9_ops()
    .control_words(&ROUNDING_BY_THREAD)
    .inputs(&[Input::Of(&[0x0000_0000, 0x3f80_0000, 0x7f80_0001])])
    .setup(|e, c| {
        let (r, _, _) = make_renderer(e, &[]);
        set(e, RETS + 0x40, 1);
        vec![r, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_62f0,
        ops::renderer_delete(Ptr<_>, u32) -> Ptr<_>
    ))
    .dx9_ops()
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        init_ops_env(e);
        install_heap(e, true);
        let (r, _, _) = make_renderer(e, &[]);
        e.register(0x00e7_5a70, |e, a| {
            e.mem.set_u32(RETS + 0x74c, a[0]);
            ret(0)
        });
        vec![r, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_a9a0,
        ops::get_d3d_format_string(i32) -> u32
    ))
    .dx9_ops()
    .inputs(&[Input::Of(&[
        0,
        20,
        21,
        22,
        23,
        24,
        25,
        26,
        27,
        28,
        29,
        30,
        31,
        32,
        33,
        34,
        35,
        36,
        40,
        41,
        50,
        51,
        60,
        61,
        62,
        63,
        64,
        70,
        71,
        73,
        75,
        77,
        79,
        80,
        100,
        101,
        102,
        111,
        112,
        113,
        114,
        115,
        116,
        0x3154_5844,
        0x3254_5844,
        0x3354_5844,
        0x3454_5844,
        0x3554_5844,
        0x3259_5559,
        0x5956_5955,
        0x4752_4247,
        0x4247_5247,
        0x3149_5441,
        0x3249_5441,
        -1i32 as u32,
        999,
    ])])
    .setup(|e, c| {
        init_ops_env(e);
        vec![c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_aed0,
        ops::find_device_framebuffer_format(Ptr, u8, u32) -> u32
    ))
    .dx9_ops()
    .inputs(&[Input::Flag, Input::Of(&[0x10, 0x20, 0x40])])
    .setup(|e, c| {
        init_ops_env(e);
        let desc = e.mem.alloc(0x140);
        let n1 = e.mem.alloc(0x10);
        let d1 = e.mem.alloc(0x10);
        set(e, d1, 0x15);
        e.mem.set_u8(d1 + 4, 1);
        e.mem.set_u8(d1 + 5, 0);
        let n2 = e.mem.alloc(0x10);
        let d2 = e.mem.alloc(0x10);
        set(e, d2, 0x17);
        e.mem.set_u8(d2 + 4, 0);
        e.mem.set_u8(d2 + 5, 1);
        set(e, n1, n2);
        set(e, n1 + 8, d1);
        set(e, n2, 0);
        set(e, n2 + 8, d2);
        set(e, desc + 0x134, n1);
        e.register(0x00e7_acb0, |_, a| {
            ret(if a[0] == 0x17 { 0x10 } else { 0x20 })
        });
        vec![desc, c.word(0), c.word(1)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_b190,
        ops::match_adapter_fullscreen_mode(Ptr, u32, u32, u32, Ptr) -> u32
    ))
    .dx9_ops()
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        init_ops_env(e);
        let desc = e.mem.alloc(0x460);
        let entries = e.mem.alloc(0x0c);
        let m0 = e.mem.alloc(0x14);
        set(e, m0, 800);
        set(e, m0 + 4, 600);
        set(e, m0 + 0xc, 0x16);
        let m1 = e.mem.alloc(0x14);
        set(e, m1, 1280);
        set(e, m1 + 4, 720);
        set(e, m1 + 0xc, 0x16);
        set(e, entries, 0);
        set(e, entries + 4, m0);
        set(e, entries + 8, m1);
        set(e, desc + 0x454, entries);
        e.mem.set_u16(desc + 0x45a, 3);
        e.register(0x00e7_af60, |_, a| ret(a[1].wrapping_add(15)));
        let refresh = e.mem.alloc(4);
        set(e, refresh, 60);
        let (w, h) = match c.word(0) {
            0 => (800, 600),
            1 => (1280, 720),
            _ => (1920, 1080),
        };
        vec![desc, 0x16, w, h, refresh]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e7_bc90,
        ops::construct_adapter_info(Ptr, u32, u32) -> Ptr
    ))
    .dx9_ops()
    .setup(|e, _| {
        init_ops_env(e);
        map_dx9_pages(e);
        let block = e.mem.alloc(0x14);
        e.register(0x00e7_bbf0, |e, a| {
            e.mem.set_u32(a[0], a[1].wrapping_add(a[2]));
            ret(0)
        });
        vec![block, 0x5555, 0x1234]
    })
    .run()
    .assert_same();
}
