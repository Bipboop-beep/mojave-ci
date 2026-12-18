//! Differential tests for `d3d_render_state` (`gamebryo-060`, 40 functions).

use super::d3d_shaders_core::{setup_base, OBJ_VT};
use super::ROUNDING_BY_THREAD;
use crate::configure::Configure;
use engine_core::entry;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::{d3d_render_state, SHADER};

const NI_NEW: u32 = 0x00aa_13e0;
const NI_DELETE: u32 = 0x00aa_1460;
const OBJECT_NET_CONSTRUCT: u32 = 0x00a5_c200;
const MEMBER_SET_UP: u32 = 0x00e6_8810;
const MEMSET: u32 = 0x00ec_61c0;

fn setup_rs_world(e: &mut Engine) -> (u32, u32) {
    setup_base(e);
    e.map(0x0101_e000, 0x1000);
    e.map(0x0107_1000, 0x1000);
    e.map(0x011c_0000, 0x1000);
    e.set_global(0x0101_e568, 255.0f64);
    e.set_global(0x0107_18c0, 1e-5f32);
    for addr in [NI_DELETE, OBJECT_NET_CONSTRUCT, MEMBER_SET_UP] {
        e.register(addr, |_, _| Ret::default());
    }
    e.register(NI_NEW, |e, a| e.mem.alloc(a[0].max(4)).into_ret());
    e.register(MEMSET, |e, a| {
        for i in 0..a[2] {
            e.mem.set_u8(a[0] + i, a[1].to_le_bytes()[0]);
        }
        a[0].into_ret()
    });
    let dev = e.mem.alloc(8);
    e.mem.set_u32(dev, OBJ_VT);
    let rs = e.mem.alloc(0x1100);
    e.mem.set_u32(rs, OBJ_VT);
    e.mem.set_u32(rs + 0x10f8, dev);
    (rs, dev)
}

#[test]
fn render_state_materials_and_properties() {
    Diff::new(entry!(
        0x00e8_7980,
        d3d_render_state::apply_material(Ptr, u32)
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_NEW])
    .setup(|e, _| {
        let (rs, _) = setup_rs_world(e);
        let rec = e.mem.alloc(0x4c);
        e.mem.set_u32(rec + 0x44, 7);
        vec![rs, rec]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_7a40,
        d3d_render_state::purge_material(Ptr, u32)
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_DELETE])
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let (rs, _) = setup_rs_world(e);
        let rec = e.mem.alloc(0x4c);
        if c.word(0) != 0 {
            let copy = e.mem.alloc(0x48);
            e.mem.set_u32(rec + 0x48, copy);
            e.mem.set_u32(rs + 0xf8, copy);
        }
        vec![rs, rec]
    })
    .run()
    .assert_same();

    let configure = |diff: Diff| {
        diff.family(&SHADER)
            .goes_by_address(&[NI_NEW])
            .setup(|e, _| {
                let (rs, _) = setup_rs_world(e);
                let def_mat = e.mem.alloc(0x4c);
                e.mem.set_u32(def_mat + 0x44, 3);
                e.mem.set_u32(0x011f_4a64, def_mat);
                e.mem.set_u32(rs + 0x74, 0x0e0f_0000);
                e.mem.set_u32(rs + 0x10e0, 0x1111);
                e.mem.set_u32(rs + 0x10e8, 0x2222);
                vec![rs]
            })
    };
    Diff::new(entry!(
        0x00e8_7a50,
        d3d_render_state::reset_shader_cache(Ptr)
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e8_7a70,
        d3d_render_state::save_shader_state(Ptr)
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e8_7a90,
        d3d_render_state::restore_shader_state(Ptr)
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e8_7ab0,
        d3d_render_state::init_render_state(Ptr)
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e8_8af0,
        d3d_render_state::apply_default_alpha(Ptr)
    ))
    .with(configure)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_7af0,
        d3d_render_state::set_renderer(Ptr, u32)
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1, 2]), Input::Flag])
    .setup(|e, c| {
        let (rs, dev) = setup_rs_world(e);
        if c.word(1) == 0 {
            e.mem.set_u32(rs + 0x10f8, 0);
        }
        let renderer = match c.word(0) {
            0 => 0,
            1 => e.mem.alloc(0x290),
            _ => {
                let r = e.mem.alloc(0x290);
                e.mem.set_u32(r + 0x288, dev);
                r
            }
        };
        vec![rs, renderer]
    })
    .run()
    .assert_same();

    Diff::new(entry!(0x00e8_7b60, d3d_render_state::set_alpha(Ptr, u32)))
        .family(&SHADER)
        .inputs(&[Input::Of(&[
            0,
            1,
            0x200,
            0x201 | (3 << 1) | (5 << 5) | (4 << 10),
        ])])
        .setup(|e, c| {
            let (rs, _) = setup_rs_world(e);
            for i in 0..16u32 {
                e.mem.set_u32(rs + 0x20 + 4 * i, 0x100 + i);
            }
            for i in 0..8u32 {
                e.mem.set_u32(rs + 0x4c + 4 * i, 0x200 + i);
            }
            let prop = e.mem.alloc(0x20);
            e.mem
                .set_u16(prop + 0x18, u16::try_from(c.word(0)).unwrap_or(0));
            e.mem.set_u8(prop + 0x1a, 0x80);
            vec![rs, prop]
        })
        .run()
        .assert_same();

    let configure = |diff: Diff| {
        diff.family(&SHADER)
            .inputs(&[Input::Of(&[0, 1, 2, 3])])
            .setup(|e, c| {
                let (rs, _) = setup_rs_world(e);
                let prop = e.mem.alloc(0x20);
                e.mem.set_u8(prop + 0x18, c.word(0).to_le_bytes()[0]);
                vec![rs, prop]
            })
    };
    Diff::new(entry!(0x00e8_7c30, d3d_render_state::set_dither(Ptr, u32)))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e8_7ea0, d3d_render_state::set_shade(Ptr, u32)))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(
        0x00e8_7ed0,
        d3d_render_state::set_specular(Ptr, u32)
    ))
    .with(configure)
    .run()
    .assert_same();

    Diff::new(entry!(0x00e8_7c50, d3d_render_state::set_fog(Ptr, u32)))
        .family(&SHADER)
        .control_words(ROUNDING_BY_THREAD)
        .inputs(&[
            Input::Of(&[0, 1, 3, 5]),
            Input::Flag,
            Input::F32,
            Input::F32,
        ])
        .float_sweep(6)
        .setup(|e, c| {
            let (rs, _) = setup_rs_world(e);
            e.mem.set_u8(rs + 8, u8::from(c.word(1) != 0));
            e.mem.set_f32(rs + 0x7c, 100.0);
            e.mem.set_f32(rs + 0x80, 50.0);
            e.mem.set_f32(rs + 0x84, 0.5);
            e.mem.set_f32(rs + 0x8c, 0.25);
            e.mem.set_f32(rs + 0x90, 0.5);
            e.mem.set_f32(rs + 0x94, 0.75);
            e.mem.set_u32(rs + 0x98, 0xff40_80bf);
            let prop = e.mem.alloc(0x30);
            e.mem
                .set_u16(prop + 0x18, u16::try_from(c.word(0)).unwrap_or(0));
            let depth = if c.f32(2) == 0.0 { 0.5 } else { c.f32(2) };
            e.mem.set_u32(prop + 0x1c, depth.to_bits());
            let r = if c.word(1) != 0 {
                c.f32(3).clamp(0.0, 1.0)
            } else {
                0.25
            };
            e.mem.set_u32(prop + 0x20, r.to_bits());
            e.mem.set_f32(prop + 0x24, 0.5);
            e.mem.set_f32(prop + 0x28, 0.75);
            vec![rs, prop]
        })
        .run()
        .assert_same();

    Diff::new(entry!(0x00e8_7ef0, d3d_render_state::set_stencil(Ptr, u32)))
        .family(&SHADER)
        .inputs(&[Input::Of(&[
            0,
            1 | (2 << 1) | (3 << 4) | (4 << 7) | (1 << 10) | (5 << 12),
        ])])
        .setup(|e, c| {
            let (rs, _) = setup_rs_world(e);
            for i in 0..16u32 {
                e.mem.set_u32(rs + 0x9c + 4 * i, 0x10 + i);
            }
            for i in 0..8u32 {
                e.mem.set_u32(rs + 0xbc + 4 * i, 0x30 + i);
                e.mem.set_u32(rs + 0xd4 + 4 * i, 0x50 + i);
            }
            e.mem.set_u32(rs + 0xf4, 1);
            let prop = e.mem.alloc(0x28);
            e.mem
                .set_u16(prop + 0x18, u16::try_from(c.word(0)).unwrap_or(0));
            e.mem.set_u32(prop + 0x1c, 0xaa);
            e.mem.set_u32(prop + 0x20, 0x55);
            vec![rs, prop]
        })
        .run()
        .assert_same();
}

#[test]
fn render_state_defaults_construct_and_accessors() {
    Diff::new(entry!(
        0x00e8_8000,
        d3d_render_state::init_default_render_states(Ptr)
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let (rs, _) = setup_rs_world(e);
        if c.word(0) != 0 {
            e.mem.set_u32(0x011b_fce8, 7);
            e.mem.set_u32(0x011b_fcec, 1);
            e.mem.set_u32(0x011b_fcf0, 0x1b);
            e.mem.set_u32(0x011b_fcf4, 0);
            e.mem.set_u32(0x011b_fcf8, u32::MAX);
        } else {
            e.mem.set_u32(0x011b_fce8, u32::MAX);
        }
        vec![rs]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_8060,
        d3d_render_state::init_default_stage_and_sampler_states(Ptr)
    ))
    .family(&SHADER)
    .inputs(&[Input::Flag])
    .setup(|e, c| {
        let (rs, _) = setup_rs_world(e);
        if c.word(0) != 0 {
            e.mem.set_u32(0x011b_f558, 2);
            e.mem.set_u32(0x011b_f560, 2);
            e.mem.set_u16(0x0126_f958 + 2, 0);
            e.mem.set_u16(0x0126_f958 + 8, 3);
            e.mem.set_u16(0x0126_f958 + 2 * 0xb, 7);
            e.mem.set_u16(0x0126_f92c + 2, 0);
            e.mem.set_u32(0x011c_04f0, 1);
            e.mem.set_u32(0x011c_04f4, 4);
            e.mem.set_u32(0x011c_04f8, 4);
            e.mem.set_u32(0x011c_04fc, 4);
            e.mem.set_u32(0x011c_0500, 0xb);
            e.mem.set_u32(0x011c_0504, 0);
            e.mem.set_u32(0x011c_0508, u32::MAX);
            e.mem.set_u32(0x011c_0538, 1);
            e.mem.set_u32(0x011c_053c, 3);
            e.mem.set_u32(0x011c_0540, u32::MAX);
        }
        vec![rs]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_81a0,
        d3d_render_state::construct(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[MEMBER_SET_UP, NI_NEW, OBJECT_NET_CONSTRUCT, MEMSET])
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::Flag, Input::F32])
    .float_sweep(6)
    .setup(|e, c| {
        let (rs, dev) = setup_rs_world(e);
        if c.word(0) == 0 {
            e.register(NI_NEW, |_, _| 0u32.into_ret());
        }
        let r = c.f32(1).clamp(0.0, 1.0);
        e.mem.set_u32(0x011f_4998, r.to_bits());
        e.mem.set_f32(0x011f_499c, 0.5);
        e.mem.set_f32(0x011f_49a0, 0.25);
        let renderer = e.mem.alloc(0x290);
        e.mem.set_u32(renderer + 0x288, dev);
        vec![rs, renderer]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_8670,
        d3d_render_state::set_scissor_test(Ptr, u32, u32)
    ))
    .family(&SHADER)
    .setup(|e, _| {
        let (rs, _) = setup_rs_world(e);
        vec![rs, 1, 2]
    })
    .run()
    .assert_same();

    let configure = |diff: Diff| {
        diff.family(&SHADER)
            .control_words(ROUNDING_BY_THREAD)
            .inputs(&[Input::F32])
            .float_sweep(6)
            .setup(|e, c| {
                let (rs, _) = setup_rs_world(e);
                e.mem.set_u32(rs + 0x84, c.f32(0).to_bits());
                e.mem.set_u32(rs + 0x88, c.f32(0).to_bits());
                vec![rs]
            })
    };
    Diff::new(entry!(0x00e8_86b0, d3d_render_state::get_max_fog_factor(Ptr) -> f32))
        .with(configure)
        .run()
        .assert_same();
    Diff::new(entry!(0x00e8_86c0, d3d_render_state::get_fog_scale(Ptr) -> f32))
        .with(configure)
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e8_86d0,
        d3d_render_state::set_max_fog_factor(Ptr, f32)
    ))
    .family(&SHADER)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::F32])
    .float_sweep(8)
    .setup(|e, c| {
        let (rs, _) = setup_rs_world(e);
        vec![rs, c.f32(0).to_bits()]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_8710,
        d3d_render_state::get_camera_near_and_far(Ptr, Ptr, Ptr)
    ))
    .family(&SHADER)
    .control_words(ROUNDING_BY_THREAD)
    .inputs(&[Input::F32, Input::F32])
    .float_sweep(6)
    .setup(|e, c| {
        let (rs, _) = setup_rs_world(e);
        e.mem.set_u32(rs + 0x78, c.f32(0).to_bits());
        e.mem.set_u32(rs + 0x7c, c.f32(1).to_bits());
        let out = e.mem.alloc(8);
        vec![rs, out, out + 4]
    })
    .run()
    .assert_same();

    let configure = |diff: Diff| {
        diff.family(&SHADER)
            .inputs(&[Input::Of(&[0, 1, 7])])
            .setup(|e, c| {
                let (rs, _) = setup_rs_world(e);
                vec![rs, c.word(0)]
            })
    };
    Diff::new(entry!(
        0x00e8_8760,
        d3d_render_state::set_left_handed(Ptr, u8)
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e8_8ab0,
        d3d_render_state::set_force_normalize_normals(Ptr, u8)
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e8_8c20,
        d3d_render_state::set_flag_byte_18(Ptr, u8)
    ))
    .with(configure)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_87d0,
        d3d_render_state::set_alpha_blend_factors(Ptr, u32, u32, u32, u32)
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[2, 5]), Input::Of(&[3, 6])])
    .setup(|e, c| {
        let (rs, _) = setup_rs_world(e);
        e.mem.set_u32(rs + 0x1b8, 2);
        e.mem.set_u32(rs + 0x1c0, 3);
        vec![rs, c.word(0), c.word(1), 0, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_8830,
        d3d_render_state::set_alpha_blend_enable(Ptr, u32, u32, u32)
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        let (rs, _) = setup_rs_world(e);
        e.mem.set_u32(rs + 0x1f8, 0);
        vec![rs, c.word(0), 0, 0]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_8860,
        d3d_render_state::get_render_state(Ptr, u32) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 7, 0x1b])])
    .setup(|e, c| {
        let (rs, _) = setup_rs_world(e);
        e.mem.set_u32(rs + 0x120 + 8 * c.word(0), 0x42 + c.word(0));
        vec![rs, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_88b0,
        d3d_render_state::get_pixel_shader(Ptr) -> u32
    ))
    .family(&SHADER)
    .setup(|e, _| {
        let (rs, _) = setup_rs_world(e);
        e.mem.set_u32(rs + 0x10e8, 0x5555);
        vec![rs]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_88c0,
        d3d_render_state::restore_pixel_shader(Ptr)
    ))
    .family(&SHADER)
    .setup(|e, _| {
        let (rs, _) = setup_rs_world(e);
        e.mem.set_u32(rs + 0x10ec, 0x6666);
        vec![rs]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_88e0,
        d3d_render_state::clear_pixel_shader(Ptr, u32)
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0x1111, 0x2222, 0x3333])])
    .setup(|e, c| {
        let (rs, _) = setup_rs_world(e);
        e.mem.set_u32(rs + 0x10e8, 0x1111);
        e.mem.set_u32(rs + 0x10ec, 0x2222);
        vec![rs, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_8980,
        d3d_render_state::get_texture_stage_state(Ptr, u32, u32) -> u32
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[1, 2])])
    .setup(|e, c| {
        let (rs, _) = setup_rs_world(e);
        e.mem.set_u16(0x0126_f958 + 2, 3);
        e.mem.set_u16(0x0126_f958 + 4, 8);
        e.mem.set_u32(rs + 0xa20 + (3 + 2 * 8) * 8, 0x7777);
        vec![rs, 2, c.word(0)]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_89b0,
        d3d_render_state::clear_texture_cache(Ptr)
    ))
    .family(&SHADER)
    .setup(|e, _| {
        let (rs, _) = setup_rs_world(e);
        for i in 0..16u32 {
            e.mem.set_u32(rs + 0x10a0 + 4 * i, 0x100 + i);
        }
        vec![rs]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_8a50,
        d3d_render_state::get_texture(Ptr, u32) -> u32
    ))
    .family(&SHADER)
    .setup(|e, _| {
        let (rs, _) = setup_rs_world(e);
        e.mem.set_u32(rs + 0x10a0 + 12, 0x8888);
        vec![rs, 3]
    })
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_8a60,
        d3d_render_state::clear_texture(Ptr, u32)
    ))
    .family(&SHADER)
    .inputs(&[Input::Of(&[0, 0x9999])])
    .setup(|e, c| {
        let (rs, _) = setup_rs_world(e);
        e.mem.set_u32(rs + 0x10a0 + 4, 0x9999);
        e.mem.set_u32(rs + 0x10a0 + 24, 0x9999);
        vec![rs, c.word(0)]
    })
    .run()
    .assert_same();

    let configure = |diff: Diff| {
        diff.family(&SHADER).setup(|e, _| {
            let (rs, _) = setup_rs_world(e);
            e.mem.set_u8(rs + 0x10f4, 1);
            e.mem.set_u8(rs + 0x10f5, 7);
            vec![rs]
        })
    };
    Diff::new(entry!(
        0x00e8_8ac0,
        d3d_render_state::get_force_normalize_normals(Ptr) -> u8
    ))
    .with(configure)
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00e8_8ae0,
        d3d_render_state::get_internal_normalize_normals(Ptr) -> u8
    ))
    .with(configure)
    .run()
    .assert_same();

    Diff::new(entry!(
        0x00e8_8bb0,
        d3d_render_state::update_render_state(Ptr, u32)
    ))
    .family(&SHADER)
    .setup(|e, _| {
        let (rs, _) = setup_rs_world(e);
        let rec = e.mem.alloc(0x14);
        for i in 0..5u32 {
            e.mem.set_u32(rec + 4 * i, 0x10 + i);
        }
        vec![rs, rec]
    })
    .run()
    .assert_same();

    let setup_destruct_rs = |e: &mut Engine, with_held: bool| -> u32 {
        let (rs, _) = setup_rs_world(e);
        if with_held {
            let obj = e.mem.alloc(8);
            e.mem.set_u32(obj, OBJ_VT);
            e.mem.set_u32(obj + 4, 1);
            e.mem.set_u32(rs + 0x74, obj);
            let obj2 = e.mem.alloc(8);
            e.mem.set_u32(obj2, OBJ_VT);
            e.mem.set_u32(obj2 + 4, 1);
            e.mem.set_u32(rs + 0x10f0, obj2);
        }
        rs
    };

    Diff::new(entry!(0x00e8_8b00, d3d_render_state::destruct(Ptr)))
        .family(&SHADER)
        .goes_by_address(&[NI_DELETE])
        .inputs(&[Input::Flag])
        .setup(move |e, c| vec![setup_destruct_rs(e, c.word(0) != 0)])
        .run()
        .assert_same();

    Diff::new(entry!(
        0x00e8_8bf0,
        d3d_render_state::scalar_deleting_destructor(Ptr, u32) -> Ptr
    ))
    .family(&SHADER)
    .goes_by_address(&[NI_DELETE])
    .inputs(&[Input::Of(&[0, 1])])
    .setup(move |e, c| vec![setup_destruct_rs(e, true), c.word(0)])
    .run()
    .assert_same();
}
