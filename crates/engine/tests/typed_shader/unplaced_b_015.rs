//! Differential tests for `engine_typed::shader::unplaced_b_015` (23 functions) and
//! `engine_typed::shader::unplaced_b_015_passes` (8 functions).

use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::{unplaced_b_015, unplaced_b_015_passes, SHADER};

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;
const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;
const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;
const NI_ALLOCATE: u32 = 0x00aa_13e0;

// Shader / scene / nimain / crt / dispatch / render / draw callees.
const EFFECT_PARAM_CONSTRUCT: u32 = 0x00b8_a9e0;
const EFFECT_PARAM_INIT_MAP: u32 = 0x00b8_ab10;
const EFFECT_PARAM_SET_PIXEL: u32 = 0x00b8_a790;
const TEXTURE_ARRAY_SET_AT: u32 = 0x00ba_3aa0;
const IMAGE_SPACE_TEX_DESTRUCT: u32 = 0x00ba_3a00;
const EFFECT_BASE_DESTROY: u32 = 0x00ba_3d30;
const EFFECT_PASSES_RESIZE: u32 = 0x00ba_3f90;
const EFFECTS_SET_ONE_INPUT: u32 = 0x00ba_3b10;
const EFFECTS_SET_TWO_INPUTS: u32 = 0x00ba_3b50;
const EFFECTS_SET_WORDS: u32 = 0x00ba_3c70;
const ELEMENT_ARRAY_SET_SIZE: u32 = 0x00a9_0180;
const EH_VECTOR_DTOR: u32 = 0x00ec_5fce;

const PASS_DELETE: u32 = 0x00e8_0190;
const STAGE_DELETE: u32 = 0x00e7_ecd0;
const CREATE_NEW_STAGE: u32 = 0x00e7_edf0;
const SETUP_STAGE: u32 = 0x00be_0cf0;
const PASS_SET_STAGE: u32 = 0x00e8_02b0;
const RSG_GET_FREE: u32 = 0x00e7_f5d0;
const RSG_SET_STATE: u32 = 0x00e7_f430;
const PASS_SET_VS: u32 = 0x00b7_9950;
const PASS_SET_PS: u32 = 0x00b8_0600;
const PASS_SET_BLEND: u32 = 0x00b8_0040;
const ASSIGN_PASS: u32 = 0x00ba_53c0;
const STAGE_SET_FILTER: u32 = 0x00e7_def0;
const STAGE_SET_ADDRESS: u32 = 0x00e7_de90;
const CONST_MAP_CONSTRUCT: u32 = 0x00b7_e330;
const NEW_PASS: u32 = 0x00e8_04d0;
const BUILD_CONST_MAPS: u32 = 0x00c0_6f80;

const SHADER_ACCUMULATOR: u32 = 0x00b4_f5c0;
const HAS_FLAG: u32 = 0x004a_2020;
const BIND_NORMAL: u32 = 0x00bb_dda0;
const BIND_DIFFUSE: u32 = 0x00bb_dcd0;
const CLEAR_TEXTURES: u32 = 0x00bb_c610;
const SHADOW_RESET: u32 = 0x00b7_8a70;
const INVERSE_SIZE: u32 = 0x00c0_2d40;
const UPDATE_STAGE_SETUP: u32 = 0x00c0_bae0;
const UPDATE_STAGE_SETUP_2: u32 = 0x00c0_bcf0;
const PAIR_STAGES: u32 = 0x00c0_bbd0;
const EMITTANCE_STAGE: u32 = 0x00c0_bc90;

// Synthetic vtables for test doubles.
const REF_VTABLE: u32 = 0x0e81_0000;
const REF_DELETE: u32 = 0x0e81_0100;
const PARAM_VTABLE: u32 = 0x0e81_0200;
const PARAM_DTOR: u32 = 0x0e81_0300;
const RENDERER_VTABLE: u32 = 0x0e81_0400;
const RENDERER_GET_OBJ: u32 = 0x0e81_0500;
const TARGET_VTABLE: u32 = 0x0e81_0600;
const TARGET_GET_WIDTH: u32 = 0x0e81_0700;
const PROG_VTABLE: u32 = 0x0e81_0800;
const PROG_ADD_80: u32 = 0x0e81_0900;
const PROG_ADD_84: u32 = 0x0e81_0910;
const GEOM_VTABLE: u32 = 0x0e81_0a00;
const GEOM_GET_TEX: u32 = 0x0e81_0b00;
const SHADER_VTABLE: u32 = 0x0e81_0c00;
const BOUND_VTABLE: u32 = 0x0e81_0e00;
const BOUND_SET_SLOT: u32 = 0x0e81_0f00;

fn fill_sentinel(e: &mut Engine, addr: u32, size: u32) {
    for off in (0..size).step_by(4) {
        e.mem.set_u32(addr + off, 0x6b6b_6b6b);
    }
}

fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::scene::SCENE)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::render::RENDER)
        .family_with_doubles(&engine_typed::draw::DRAW)
}

fn register_ref_counting(e: &mut Engine) {
    e.register(IMPORT_INTERLOCKED_INCREMENT, |e, a| {
        let next = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], next);
        next.into_ret()
    });
    e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
        let next = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], next);
        next.into_ret()
    });
    e.register(REF_DELETE, |e, a| {
        e.mem.set_u32(a[0] + 8, 0xdead_0001);
        Ret::default()
    });
    e.put_vtable(REF_VTABLE, &[0, REF_DELETE]);
}

fn make_ref_obj(e: &mut Engine, refs: u32) -> u32 {
    let p = e.mem.alloc(0x14);
    fill_sentinel(e, p, 0x14);
    e.mem.set_u32(p, REF_VTABLE);
    e.mem.set_u32(p + 4, refs);
    p
}

fn register_effect_doubles(e: &mut Engine) {
    e.register(MEMORY_ALLOCATE, |e, a| {
        let p = e.mem.alloc(a[1]);
        fill_sentinel(e, p, a[1]);
        p.into_ret()
    });
    e.register(PARAM_DTOR, |e, a| {
        e.mem.set_u32(a[0] + 8, a[1] ^ 0xbeef_0000);
        Ret::default()
    });
    e.put_vtable(PARAM_VTABLE, &[PARAM_DTOR]);
    e.register(EFFECT_PARAM_CONSTRUCT, |e, a| {
        e.mem.set_u32(a[0], PARAM_VTABLE);
        e.mem.set_u8(a[0] + 0x55, 1);
        e.mem.set_u8(a[0] + 0x56, 1);
        a[0].into_ret()
    });
    e.register(EFFECT_PARAM_INIT_MAP, |e, a| {
        e.mem.set_u32(a[0] + 0x10, a[1]);
        e.mem.set_u32(a[0] + 0x14, a[2]);
        Ret::default()
    });
    e.register(EFFECT_PARAM_SET_PIXEL, |e, a| {
        let base = a[0] + 0x20 + a[1] * 0x10;
        e.mem.set_u32(base, a[2]);
        e.mem.set_u32(base + 4, a[3]);
        e.mem.set_u32(base + 8, a[4]);
        e.mem.set_u32(base + 12, a[5]);
        Ret::default()
    });
    e.register(TEXTURE_ARRAY_SET_AT, |e, a| {
        let arr = e.mem.u32(a[0] + 4);
        let val = e.mem.u32(a[2]);
        e.mem.set_u32(arr + 4 * a[1], val);
        Ret::default()
    });
    e.register(IMAGE_SPACE_TEX_DESTRUCT, |e, a| {
        e.mem.set_u32(a[0], 0xdead_0002);
        Ret::default()
    });
    e.register(EFFECT_BASE_DESTROY, |e, a| {
        e.mem.set_u32(a[0] + 4, 0xdead_0003);
        Ret::default()
    });
    e.register(EFFECT_PASSES_RESIZE, |e, a| {
        e.mem.set_u32(a[0] + 0x0c, a[1]);
        Ret::default()
    });
    e.register(EFFECTS_SET_ONE_INPUT, |e, a| {
        e.mem.set_u32(a[0] + 0x40, a[1] ^ a[2] ^ a[3]);
        Ret::default()
    });
    e.register(EFFECTS_SET_TWO_INPUTS, |e, a| {
        e.mem.set_u32(a[0] + 0x44, a[1] ^ a[2] ^ a[3] ^ a[4] ^ a[5]);
        Ret::default()
    });
    e.register(EFFECTS_SET_WORDS, |e, a| {
        e.mem.set_u32(a[0] + 0x48, a[1] ^ a[2] ^ a[3] ^ a[4]);
        Ret::default()
    });
    e.register(ELEMENT_ARRAY_SET_SIZE, |e, a| {
        e.mem.set_u32(a[0] + 8, a[1]);
        Ret::default()
    });
}

fn make_effect(e: &mut Engine, param_count: u32, non_null_mask: u32) -> u32 {
    let this = e.mem.alloc(0xd0);
    fill_sentinel(e, this, 0xd0);
    let list = e.mem.alloc(param_count.max(4) * 4);
    fill_sentinel(e, list, param_count.max(4) * 4);
    for i in 0..param_count {
        let p = if non_null_mask & (1 << i) != 0 {
            let p = e.mem.alloc(0x88);
            fill_sentinel(e, p, 0x88);
            e.mem.set_u32(p, PARAM_VTABLE);
            p
        } else {
            0
        };
        e.mem.set_u32(list + 4 * i, p);
    }
    e.mem.set_u32(this + 0x1c, list);
    this
}

fn make_manager(e: &mut Engine) -> u32 {
    let mgr = e.mem.alloc(0x10);
    let holder = e.mem.alloc(0x100);
    for off in (0..0x100u32).step_by(4) {
        e.mem.set_u32(holder + off, 0x3000_0000 + off);
    }
    e.mem.set_u32(mgr + 8, holder);
    mgr
}

// ---- ImageSpaceEffect tests (12) -------------------------------------------

#[test]
fn effect_motion_blur_destroy() {
    Diff::new(entry!(
        0x00c0_48b0,
        unplaced_b_015::effect_motion_blur_destroy(Ptr)
    ))
    .with(check)
    .local_at(TEXTURE_ARRAY_SET_AT, 2, 4)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        register_effect_doubles(e);
        let this = make_effect(e, 1, c.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn effect_motion_blur_is_active() {
    Diff::new(entry!(
        0x00c0_4990,
        unplaced_b_015::effect_motion_blur_is_active(Ptr) -> bool
    ))
    .with(check)
    .inputs(&[
        Input::Of(&[0, 4, 5, 6]),
        Input::Of(&[0, 1]),
        Input::Of(&[
            0x0000_0000, // +0.0
            0x8000_0000, // -0.0
            0x3ebd_70a4, // 0.37
            0xbf2e_147b, // -0.68
            0x7f80_0001, // sNaN
            0x7fc0_0000, // qNaN
        ]),
    ])
    .setup(|e, c| {
        e.map(0x011f_9000, 0x1000);
        e.map(0x0120_2000, 0x1000);
        e.mem.set_u32(0x011f_91c0, c.word(0));
        e.mem.set_u8(0x0120_24a0, c.word(1) as u8);
        let this = e.mem.alloc(0x70);
        fill_sentinel(e, this, 0x70);
        e.mem.set_u32(this + 0x58, c.word(2));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn effect_motion_blur_setup() {
    Diff::new(entry!(
        0x00c0_4aa0,
        unplaced_b_015::effect_motion_blur_setup(Ptr, Ptr, u32)
    ))
    .with(check)
    .local_at(TEXTURE_ARRAY_SET_AT, 2, 4)
    .inputs(&[Input::Of(&[0x3ebd_70a4, 0xbf4c_cccd, 0x7f80_0001])])
    .setup(|e, c| {
        register_effect_doubles(e);
        let this = make_effect(e, 1, 0);
        e.mem.set_u32(this + 0x58, c.word(0));
        let mgr = make_manager(e);
        vec![this, mgr, 0x1234]
    })
    .run()
    .assert_same();
}

#[test]
fn effect_motion_blur_update_params() {
    // Mode covers global flag 0/1, limit >0/<=0, width positive/negative i32, sNaN.
    Diff::new(entry!(
        0x00c0_4b90,
        unplaced_b_015::effect_motion_blur_update_params(Ptr, u32) -> bool
    ))
    .with(check)
    .inputs(&[
        Input::Of(&[0, 1, 2]),
        Input::Of(&[1280, 777, 0x8000_0500, 0xffff_ff9c]),
        Input::Of(&[0x3ebd_70a4, 0xbf38_51ec, 0x7f80_0001]),
    ])
    .setup(|e, c| {
        register_effect_doubles(e);
        for page in [0x0109_9000u32, 0x011f_9000, 0x0120_0000, 0x0120_2000] {
            e.map(page, 0x1000);
        }
        e.mem.set_u32(0x0109_9378, 0x4f80_0000); // 4294967296.0
        let mode = c.word(0);
        let width = c.word(1);
        let strength = c.word(2);
        e.mem.set_u8(0x0120_2498, u8::from(mode == 0));
        e.mem.set_u32(
            0x011f_9418,
            if mode == 1 {
                0x3e99_999a // 0.3
            } else {
                0xbf19_999a // -0.6
            },
        );

        let target_obj = e.mem.alloc(0x20);
        let this = make_effect(e, 1, 1);
        e.register_double(TARGET_GET_WIDTH, move |e, args| {
            assert_eq!(args, &[target_obj, 0]);
            // The numerator was loaded before this call, the third component after it.
            e.mem.set_u32(this + 0x5c, (-3.375f32).to_bits());
            e.mem.set_u32(this + 0x60, 0.713f32.to_bits());
            width.into_ret()
        });
        let mut t_slots = vec![0u32; 0x94 / 4];
        t_slots[0x90 / 4] = TARGET_GET_WIDTH;
        e.put_vtable(TARGET_VTABLE, &t_slots);
        e.mem.set_u32(target_obj, TARGET_VTABLE);

        let renderer = e.mem.alloc(0x20);
        e.register_double(RENDERER_GET_OBJ, move |_, _| target_obj.into_ret());
        let mut r_slots = vec![0u32; 0xcc / 4];
        r_slots[0xc8 / 4] = RENDERER_GET_OBJ;
        e.put_vtable(RENDERER_VTABLE, &r_slots);
        e.mem.set_u32(renderer, RENDERER_VTABLE);
        e.mem.set_u32(0x011f_9508, renderer);

        let cam = e.mem.alloc(0xa0);
        fill_sentinel(e, cam, 0xa0);
        e.mem.set_u32(cam + 0x6c, 0x3ebd_70a4); // 0.37
        e.mem.set_u32(cam + 0x78, 0xbf4a_3d71); // -0.79
        e.mem.set_u32(cam + 0x84, 0x3ef5_c28f); // 0.48
        e.mem.set_u32(cam + 0x70, 0xbf1c_28f6); // -0.61
        e.mem.set_u32(cam + 0x7c, 0x3e8a_3d71); // 0.27
        e.mem.set_u32(cam + 0x88, 0x3f3d_70a4); // 0.74
        e.mem.set_u32(0x011f_917c, cam);

        e.mem.set_u32(0x0120_04f0, 0x4015_c28f); // 2.34
        e.mem.set_u32(0x0120_04f4, 0xbfa3_d70a); // -1.28
        e.mem.set_u32(0x0120_04f8, 0x3f6e_147b); // 0.93

        e.mem.set_u32(this + 0x58, strength);
        e.mem.set_u32(this + 0x5c, 0x418d_999a); // 17.7
        e.mem.set_u32(this + 0x60, 0x3e6b_851f); // 0.23
        vec![this, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn effect_cinematic_destroy() {
    Diff::new(entry!(
        0x00c0_4da0,
        unplaced_b_015::effect_cinematic_destroy(Ptr)
    ))
    .with(check)
    .local_at(TEXTURE_ARRAY_SET_AT, 2, 4)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        register_effect_doubles(e);
        let this = make_effect(e, 1, c.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn effect_cinematic_build_constants() {
    Diff::new(entry!(
        0x00c0_4f50,
        unplaced_b_015::effect_cinematic_build_constants(Ptr) -> u32
    ))
    .with(check)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0x3ebd_70a4, 0x3f57_0a3d, 0x7f80_0001, 0x8000_0000]),
        Input::Of(&[0x3f23_d70a, 0x3ebd_70a4, 0x7fc0_0001, 0]),
    ])
    .setup(|e, c| {
        let this = e.mem.alloc(0xd0);
        fill_sentinel(e, this, 0xd0);
        e.mem.set_u8(this + 0x58, c.word(0) as u8);
        let other = e.mem.alloc(0x20);
        e.mem.set_u32(other, 0x3e99_999a);
        e.mem.set_u32(other + 4, 0x3f19_999a);
        e.mem.set_u32(other + 8, 0xbf4c_cccd);
        e.mem.set_u32(other + 0xc, c.word(1));
        e.mem.set_u32(this + 0x5c, other);

        let data = e.mem.alloc(0x34);
        for i in 0..12u32 {
            e.mem.set_u32(data + 4 * i, 0x3e80_0000 + i * 0x0011_1111);
        }
        e.mem.set_u32(data + 0xc, c.word(2));
        e.mem.set_u32(this + 0x60, data);
        e.mem.set_u32(this + 0x68, 0x3f0a_3d71);
        e.mem.set_u32(this + 0x6c, 0x3f63_d70a);
        e.mem.set_u32(this + 0x70, 0x3ea8_f5c3);
        e.mem.set_u32(this + 0x74, 0xbf05_1eb8);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn effect_refraction_destroy() {
    Diff::new(entry!(
        0x00c0_5250,
        unplaced_b_015::effect_refraction_destroy(Ptr)
    ))
    .with(check)
    .local_at(TEXTURE_ARRAY_SET_AT, 2, 4)
    .inputs(&[Input::Of(&[0, 0b101, 0b111])])
    .setup(|e, c| {
        register_effect_doubles(e);
        e.register(EH_VECTOR_DTOR, |e, a| {
            e.mem.set_u32(a[0], a[1] ^ a[2] ^ a[3]);
            Ret::default()
        });
        let this = make_effect(e, 3, c.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn effect_refraction_update_params() {
    Diff::new(entry!(
        0x00c0_53c0,
        unplaced_b_015::effect_refraction_update_params(Ptr, u32) -> bool
    ))
    .with(check)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0x3ebd_70a4, 0xbf2e_147b, 0x7f80_0001]),
    ])
    .setup(|e, c| {
        register_effect_doubles(e);
        for page in [0x0101_e000u32, 0x011a_e000, 0x0120_0000] {
            e.map(page, 0x1000);
        }
        e.mem.set_u32(0x011a_e6c8, 0x3f33_3333); // 0.7
        e.mem.set_u32(0x011a_e6cc, 0x3e4c_cccd); // 0.2
        e.mem.set_u32(0x0101_e570, 0x4080_0000); // 4.0

        let this = make_effect(e, 1, 1);
        let obj = if c.word(0) != 0 {
            let p = e.mem.alloc(0x10);
            e.mem.set_u32(p + 4, c.word(1));
            e.mem.set_u32(p + 8, 0x3f1e_b852);
            p
        } else {
            0
        };
        e.mem.set_u32(this + 0x58, obj);
        vec![this, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn effect_refraction_setup() {
    Diff::new(entry!(
        0x00c0_54c0,
        unplaced_b_015::effect_refraction_setup(Ptr, Ptr, u32)
    ))
    .with(check)
    .local_at(TEXTURE_ARRAY_SET_AT, 2, 4)
    .inputs(&[Input::Of(&[0x3f33_3333, 0x7f80_0001])])
    .setup(|e, c| {
        register_effect_doubles(e);
        e.map(0x011a_e000, 0x1000);
        e.mem.set_u32(0x011a_e6c8, c.word(0));
        e.mem.set_u32(0x011a_e6cc, 0x3e4c_cccd);
        let this = make_effect(e, 3, 0);
        let mgr = make_manager(e);
        vec![this, mgr, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn effect_volumetric_fog_destroy() {
    Diff::new(entry!(
        0x00c0_56a0,
        unplaced_b_015::effect_volumetric_fog_destroy(Ptr)
    ))
    .with(check)
    .local_at(TEXTURE_ARRAY_SET_AT, 2, 4)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| {
        register_effect_doubles(e);
        let this = make_effect(e, 1, c.word(0));
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn effect_volumetric_fog_update_params() {
    Diff::new(entry!(
        0x00c0_5730,
        unplaced_b_015::effect_volumetric_fog_update_params(Ptr, u32) -> bool
    ))
    .with(check)
    .inputs(&[Input::Of(&[0x3ebd_70a4, 0xbf4c_cccd, 0x7f80_0001])])
    .setup(|e, c| {
        register_effect_doubles(e);
        let this = make_effect(e, 1, 1);
        e.mem.set_u32(this + 0x58, c.word(0));
        e.mem.set_u32(this + 0x5c, 0x3f2e_147b);
        e.mem.set_u32(this + 0x60, 0x3f59_999a);
        vec![this, 0]
    })
    .run()
    .assert_same();
}

#[test]
fn effect_volumetric_fog_setup() {
    Diff::new(entry!(
        0x00c0_5780,
        unplaced_b_015::effect_volumetric_fog_setup(Ptr, Ptr, u32)
    ))
    .with(check)
    .local_at(TEXTURE_ARRAY_SET_AT, 2, 4)
    .setup(|e, _| {
        register_effect_doubles(e);
        let this = make_effect(e, 1, 0);
        let mgr = make_manager(e);
        vec![this, mgr, 0]
    })
    .run()
    .assert_same();
}

// ---- Lighting30Shader helper / picker tests (11) ---------------------------

fn register_pass_doubles(e: &mut Engine, allow_alloc_fail: bool) {
    register_ref_counting(e);
    e.register(PASS_DELETE, |e, a| {
        e.mem.set_u32(a[0] + 0x68, 0xdead_0010);
        Ret::default()
    });
    e.register(STAGE_DELETE, |e, a| {
        e.mem.set_u32(a[0] + 0x68, 0xdead_0011);
        Ret::default()
    });
    e.register(CREATE_NEW_STAGE, |e, a| {
        let old = e.mem.u32(a[0]);
        if old != 0 {
            let c = e.mem.u32(old + 0x60).wrapping_sub(1);
            e.mem.set_u32(old + 0x60, c);
        }
        let s = e.mem.alloc(0x70);
        fill_sentinel(e, s, 0x70);
        e.mem.set_u32(s + 0x60, 1);
        e.mem.set_u32(a[0], s);
        Ret::default()
    });
    e.register(SETUP_STAGE, |e, a| {
        e.mem.set_u32(a[0] + 0x10, a[1]);
        e.mem.set_u32(a[0] + 0x14, a[2]);
        e.mem.set_u32(a[0] + 0x18, a[3]);
        e.mem.set_u32(a[0] + 0x1c, a[4]);
        Ret::default()
    });
    e.register(PASS_SET_STAGE, |e, a| {
        let idx = a[1];
        e.mem.set_u32(a[0] + 0x14, idx.wrapping_add(1));
        e.mem.set_u32(a[0] + 0x18, idx.wrapping_add(1));
        e.mem.set_u32(a[0] + 0x20, a[2]);
        Ret::default()
    });
    e.register(RSG_GET_FREE, |e, _| {
        let p = e.mem.alloc(0x20);
        fill_sentinel(e, p, 0x20);
        p.into_ret()
    });
    e.register(RSG_SET_STATE, |e, a| {
        e.mem.set_u32(a[0], a[1]);
        e.mem.set_u32(a[0] + 4, a[2]);
        e.mem.set_u32(a[0] + 8, a[3]);
        Ret::default()
    });
    e.register(PASS_SET_VS, |e, a| {
        e.mem.set_u32(a[0] + 0x5c, a[1]);
        Ret::default()
    });
    e.register(PASS_SET_PS, |e, a| {
        e.mem.set_u32(a[0] + 0x44, a[1]);
        Ret::default()
    });
    e.register(PASS_SET_BLEND, |e, a| {
        e.mem
            .set_u32(a[0] + 0x50, a[1] ^ (a[2] << 8) ^ (a[3] << 16));
        Ret::default()
    });
    e.register(ASSIGN_PASS, |e, a| {
        let next = e.mem.u32(a[1]);
        e.mem.set_u32(a[0], next);
        Ret::default()
    });
    e.register(STAGE_SET_FILTER, |e, a| {
        e.mem.set_u32(a[0] + 0x24, a[1]);
        Ret::default()
    });
    e.register(STAGE_SET_ADDRESS, |e, a| {
        e.mem.set_u32(a[0] + 0x28, a[1]);
        Ret::default()
    });
    e.register_double(NI_ALLOCATE, move |e, a| {
        if allow_alloc_fail {
            0.into_ret()
        } else {
            let p = e.mem.alloc(a[0]);
            fill_sentinel(e, p, a[0]);
            p.into_ret()
        }
    });
}

fn make_pass(e: &mut Engine, stage_count: u32, with_rsg: bool, refs: u32) -> u32 {
    let p = e.mem.alloc(0x70);
    fill_sentinel(e, p, 0x70);
    let stages = e.mem.alloc(0x40);
    for i in 0..16u32 {
        let st = e.mem.alloc(0x70);
        fill_sentinel(e, st, 0x70);
        e.mem.set_u32(st + 0x60, 2);
        e.mem.set_u32(stages + 4 * i, st);
    }
    e.mem.set_u32(p + 0x14, stage_count);
    e.mem.set_u32(p + 0x18, stage_count);
    e.mem.set_u32(p + 0x24, stages);
    let rsg = if with_rsg {
        let r = e.mem.alloc(0x20);
        fill_sentinel(e, r, 0x20);
        r
    } else {
        0
    };
    e.mem.set_u32(p + 0x30, rsg);
    e.mem.set_u32(p + 0x34, 0);
    e.mem.set_u32(p + 0x44, 0);
    e.mem.set_u32(p + 0x48, 0);
    e.mem.set_u32(p + 0x5c, 0);
    e.mem.set_u32(p + 0x64, refs);
    p
}

#[test]
fn pack_stage_mask() {
    Diff::new(entry!(
        0x00c0_6dc0,
        unplaced_b_015::pack_stage_mask(u32, u32, u32, u32, u32, u32, u32, u32) -> u32
    ))
    .with(check)
    .inputs(&[
        Input::Of(&[0, 1, 0xff]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 0x80]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1]),
        Input::Of(&[0, 1, 0xff]),
    ])
    .max_cases(64)
    .run()
    .assert_same();
}

#[test]
fn lighting30_setup_pass_stages() {
    Diff::new(entry!(
        0x00c0_6e10,
        unplaced_b_015::lighting30_setup_pass_stages(Ptr, u32)
    ))
    .with(check)
    .local_at(CREATE_NEW_STAGE, 0, 4)
    .inputs(&[Input::Of(&[0, 7, 10]), Input::Of(&[0x00, 0x55, 0xaa, 0xff])])
    .setup(|e, c| {
        register_pass_doubles(e, false);
        let pass = make_pass(e, c.word(0), false, 2);
        vec![pass, c.word(1)]
    })
    .run()
    .assert_same();
}

#[test]
fn lighting30_build_constant_maps() {
    Diff::new(entry!(
        0x00c0_6f80,
        unplaced_b_015::lighting30_build_constant_maps(Ptr)
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 2])])
    .setup(|e, c| {
        let mode = c.word(0);
        register_pass_doubles(e, mode == 2);
        for page in [0x0120_0000u32, 0x0120_1000] {
            e.map(page, 0x1000);
        }
        const ADDS: u32 = 0x0120_1ff0;
        const MAPS: u32 = ADDS + 4;
        e.mem.set_u32(ADDS, 0);
        e.mem.set_u32(MAPS, 0);
        e.register(PROG_ADD_80, |e, a| {
            e.mem.set_u32(ADDS, e.mem.u32(ADDS) + 1);
            let n = e.mem.u32(a[0] + 0x10);
            e.mem.set_u32(a[0] + 0x10, n.wrapping_add(1));
            e.mem.set_u32(a[0] + 0x14, a[1]);
            Ret::default()
        });
        e.register(PROG_ADD_84, |e, a| {
            e.mem.set_u32(ADDS, e.mem.u32(ADDS) + 1);
            let n = e.mem.u32(a[0] + 0x18);
            e.mem.set_u32(a[0] + 0x18, n.wrapping_add(1));
            e.mem.set_u32(a[0] + 0x1c, a[1]);
            Ret::default()
        });
        let mut p_slots = vec![0u32; 0x88 / 4];
        p_slots[0x04 / 4] = REF_DELETE;
        p_slots[0x80 / 4] = PROG_ADD_80;
        p_slots[0x84 / 4] = PROG_ADD_84;
        e.put_vtable(PROG_VTABLE, &p_slots);

        e.register(CONST_MAP_CONSTRUCT, |e, a| {
            let count = e.mem.u32(MAPS);
            assert_eq!(a[2], (count % 2) * 2);
            if count == 12 {
                // Six passes select all 27 constants except the six null entries.
                assert_eq!(e.mem.u32(ADDS), 6 * 21);
            }
            e.mem.set_u32(MAPS, count + 1);
            e.mem.set_u32(a[0], PROG_VTABLE);
            e.mem.set_u32(a[0] + 4, 0);
            e.mem.set_u32(a[0] + 8, a[1]);
            e.mem.set_u32(a[0] + 0x0c, a[2]);
            e.mem.set_u32(a[0] + 0x10, 0);
            e.mem.set_u32(a[0] + 0x18, 0);
            a[0].into_ret()
        });

        // Populate constants at 01201080..012010ec (mix of 0x2000_0000, other, and null).
        for idx in 0..27u32 {
            let addr = 0x0120_1080 + 4 * idx;
            let c_obj = if idx % 5 == 0 {
                0
            } else {
                let p = e.mem.alloc(0x18);
                e.mem.set_u32(
                    p + 0x14,
                    if idx % 2 == 0 {
                        0x2000_0001
                    } else {
                        0x1000_0001
                    },
                );
                p
            };
            e.mem.set_u32(addr, c_obj);
        }

        // Populate 0x70 passes (mode 0: distinct passes; mode 1: reuse adjacent passes).
        let shared_pass = make_pass(e, 4, true, 5);
        for idx in 0..0x70u32 {
            let pass = if mode == 1 && idx % 3 != 0 {
                shared_pass
            } else {
                let p = make_pass(e, 4, true, if idx % 4 == 0 { 1 } else { 3 });
                if idx == 0 {
                    let old_vs = make_ref_obj(e, 1);
                    let old_ps = make_ref_obj(e, 2);
                    e.mem.set_u32(p + 0x48, old_vs);
                    e.mem.set_u32(p + 0x34, old_ps);
                }
                p
            };
            e.mem.set_u32(0x0120_0ec0 + 4 * idx, pass);
            // Set masks so both vs (17 bits) and ps (10 bits) loops fire on several indices.
            let vmask = if mode != 2 && idx < 6 { 0x0003_ffff } else { 0 };
            let pmask = if mode != 2 && idx < 6 { 0x0000_07fe } else { 0 };
            e.mem.set_u32(0x0120_0a28 + 4 * idx, vmask);
            e.mem.set_u32(0x0120_0868 + 4 * idx, pmask);
        }

        let this = e.mem.alloc(0x80);
        fill_sentinel(e, this, 0x80);
        e.mem.set_u32(this + 0x18, 0x4444_5555);
        let shared_ps = make_ref_obj(e, 2);
        let shared_vs = make_ref_obj(e, 2);
        e.mem.set_u32(this + 0x6c, shared_ps);
        e.mem.set_u32(this + 0x70, shared_vs);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn lighting30_setup_shadow_stage() {
    // Tests: vcall non-zero; vcall 0 + listed pass; vcall 0 + flag 0x20000 + non-null/null 011f9544;
    // vcall 0 + no flag 0x20000 + 011f9427 set/clear.
    Diff::new(entry!(
        0x00c0_bc00,
        unplaced_b_015::lighting30_setup_shadow_stage(Ptr, u32, u32, u32) -> u32
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 2, 3, 4, 5, 6])])
    .setup(|e, c| {
        let mode = c.word(0);
        e.map(0x011f_9000, 0x1000);
        e.mem.set_u32(0x011f_95d4, 0xaaaa_1111);
        e.mem
            .set_u32(0x011f_9544, if mode == 3 { 0 } else { 0xbbbb_2222 });
        e.mem.set_u8(0x011f_9427, u8::from(mode == 4));

        let acc = e.mem.alloc(0x1a0);
        e.mem.set_u32(acc + 0x194, 0x7777_8888);
        e.register_double(SHADER_ACCUMULATOR, move |_, _| acc.into_ret());
        e.register(HAS_FLAG, |e, a| {
            e.mem.set_u32(a[0] + 0x40, a[1]);
            1u32.into_ret()
        });

        let vret: u32 = if mode == 0 { 0xcccc_3333 } else { 0 };
        e.register_double(GEOM_GET_TEX, move |_, _| vret.into_ret());
        let mut g_slots = vec![0u32; 0xf8 / 4];
        g_slots[0xf4 / 4] = GEOM_GET_TEX;
        e.put_vtable(GEOM_VTABLE, &g_slots);

        let geom = e.mem.alloc(0x60);
        fill_sentinel(e, geom, 0x60);
        e.mem.set_u32(geom, GEOM_VTABLE);
        e.mem.set_u32(
            geom + 0x20,
            if matches!(mode, 2 | 3) {
                0x0002_0000
            } else {
                0
            },
        );

        let owner = e.mem.alloc(0x30);
        let stages = e.mem.alloc(0x20);
        let stage1 = e.mem.alloc(0x20);
        fill_sentinel(e, stage1, 0x20);
        e.mem.set_u32(stages + 4, stage1);
        e.mem.set_u32(owner + 0x24, stages);

        let pass = match mode {
            1 => 0x1be,
            6 => 0x1c0,
            _ => 0x1bd,
        };
        let this = e.mem.alloc(0x20);
        vec![this, owner, geom, pass]
    })
    .run()
    .assert_same();
}

#[test]
fn lighting30_pick_pass() {
    // Include each dispatch-table entry, the gaps and out-of-range values.
    Diff::new(entry!(
        0x00c0_bd40,
        unplaced_b_015::lighting30_pick_pass(Ptr, u32, u32) -> u32
    ))
    .with(check)
    .inputs(&[Input::Of(&super::EVERY_PASS_TYPE), Input::Of(&[0, 1])])
    .max_cases(super::EVERY_PASS_TYPE.len() * 2)
    .setup(|e, c| {
        let pass_id = c.word(0);
        let alt = c.word(1) != 0;
        for page in [0x011f_4000u32, 0x011f_9000, 0x0120_0000, 0x0120_1000] {
            e.map(page, 0x1000);
        }

        // Register doubles for helper callees.
        let acc = e.mem.alloc(0x1a0);
        e.register_double(SHADER_ACCUMULATOR, move |_, _| acc.into_ret());
        e.register(HAS_FLAG, |_, _| 0u32.into_ret());
        e.register(BIND_NORMAL, |e, a| {
            e.mem.set_u32(a[2] + 0x10, a[1]);
            Ret::default()
        });
        e.register(BIND_DIFFUSE, |e, a| {
            e.mem.set_u32(a[2] + 0x14, a[1]);
            Ret::default()
        });
        e.register(CLEAR_TEXTURES, |e, a| {
            e.mem.set_u32(a[1] + 0x18, a[2]);
            Ret::default()
        });
        e.register(SHADOW_RESET, |e, _| {
            e.mem.set_u32(0x0120_1390, 0x1122_3344);
            Ret::default()
        });
        e.register_double(INVERSE_SIZE, move |_, _| {
            let v: f32 = if alt { -0.37125 } else { 0.14285715 };
            v.into_ret()
        });
        e.register(UPDATE_STAGE_SETUP, |e, a| {
            e.mem.set_u32(a[1] + 0x1c, a[2] ^ a[3]);
            Ret::default()
        });
        e.register(UPDATE_STAGE_SETUP_2, |e, a| {
            e.mem.set_u32(a[1] + 0x20, a[2] ^ a[3]);
            Ret::default()
        });
        e.register(PAIR_STAGES, |e, a| {
            e.mem.set_u32(a[1] + 0x28, 0x5566_7788);
            Ret::default()
        });
        e.register(EMITTANCE_STAGE, |e, a| {
            e.mem.set_u32(a[1] + 0x2c, a[2]);
            Ret::default()
        });

        // Distinct owners expose a wrong pass lookup even when the stages are shared.
        let stages = e.mem.alloc(0x20);
        for i in 0..8u32 {
            let st = e.mem.alloc(0x18);
            fill_sentinel(e, st, 0x18);
            e.mem.set_u32(stages + 4 * i, st);
        }
        let owners = e.mem.alloc(0x70 * 0x40);
        for index in 0..0x70u32 {
            let addr = 0x0120_0ec0 + index * 4;
            let owner = owners + index * 0x40;
            fill_sentinel(e, owner, 0x40);
            e.mem.set_u32(owner + 0x24, stages);
            e.mem.set_u32(addr, owner);
        }

        // ShadowOffset globals (fractional floats!).
        let holder_ptr = e.mem.alloc(0x10);
        let holder = e.mem.alloc(0x30);
        let pos = if alt {
            0
        } else {
            let p = e.mem.alloc(0x10);
            e.mem.set_u32(p, 0x4125_999a); // 10.35
            e.mem.set_u32(p + 4, 0xc095_1eb8); // -4.66
            e.mem.set_u32(p + 8, 0x3ebd_70a4); // 0.37
            p
        };
        e.mem.set_u32(holder + 0x20, pos);
        e.mem.set_u32(holder_ptr, holder);
        e.mem.set_u32(0x011f_91e0, holder_ptr);
        e.mem.set_u32(0x011f_4288, 0x3f2e_147b); // 0.68
        e.mem.set_u32(0x011f_428c, 0xbf98_51ec); // -1.19
        e.mem.set_u32(0x011f_4290, 0x4049_0fdb); // 3.1415927
        e.mem.set_u32(0x011f_474c, 0x3e6b_851f); // 0.23
        e.mem.set_u32(0x011f_4750, 0x3f57_0a3d); // 0.84
        e.mem.set_u32(0x011f_4754, 0xbf0a_3d71); // -0.54

        // UnflaggedLight globals.
        let light_holder = e.mem.alloc(0x10);
        let light_inner = e.mem.alloc(0x40);
        let light_obj = e.mem.alloc(0x60);
        e.mem.set_u32(
            light_obj + 0x58,
            if alt { 0x7f80_0001 } else { 0x3f3d_70a4 },
        );
        e.mem.set_u32(light_inner + 0x30, light_obj);
        e.mem.set_u32(light_holder + 8, light_inner);
        e.mem.set_u32(0x011f_91ac, light_holder);

        e.mem.set_u32(0x011f_9510, 0x9988_7766);
        e.mem.set_u32(0x011f_9530, 0x6655_4433);
        e.mem.set_u32(0x011f_95d4, 0x2211_00ff);

        // Geometry object with vtable + sub-blocks at +0xac, +0xb0, +0xb4, floats at +0xe8/+0xec.
        e.register(GEOM_GET_TEX, |_, a| (0x7000_0000 + a[1]).into_ret());
        let mut g_slots = vec![0u32; 0xf8 / 4];
        g_slots[0xf4 / 4] = GEOM_GET_TEX;
        e.put_vtable(GEOM_VTABLE, &g_slots);

        let geom = e.mem.alloc(0x100);
        fill_sentinel(e, geom, 0x100);
        e.mem.set_u32(geom, GEOM_VTABLE);
        for i in 0..4u32 {
            e.mem.set_u32(geom + 0x84 + 4 * i, 0x1000_0000 + i);
        }
        let sub_ac = e.mem.alloc(0x10);
        e.mem.set_u32(sub_ac, 0xaaaa_0001);
        e.mem.set_u32(sub_ac + 4, 0xaaaa_0002);
        let sub_b0 = e.mem.alloc(0x10);
        e.mem.set_u32(sub_b0, if alt { 0 } else { 0xbbbb_0001 });
        e.mem.set_u32(sub_b0 + 4, 0xbbbb_0002);
        let sub_b4 = e.mem.alloc(0x10);
        e.mem.set_u32(sub_b4, 0xcccc_0001);
        e.mem.set_u32(geom + 0xac, sub_ac);
        e.mem.set_u32(geom + 0xb0, sub_b0);
        e.mem.set_u32(geom + 0xb4, sub_b4);
        e.mem
            .set_u32(geom + 0xe8, if alt { 0x7f80_0001 } else { 0x3ebd_70a4 });
        e.mem.set_u32(geom + 0xec, 0xbf4c_cccd);

        let this = e.mem.alloc(0x20);
        vec![this, pass_id, geom]
    })
    .run()
    .assert_same();
}

#[test]
fn shader_init_passes_21() {
    Diff::new(entry!(
        0x00c0_d170,
        unplaced_b_015::shader_init_passes_21(Ptr) -> bool
    ))
    .with(check)
    .setup(|e, _| {
        e.map(0x0120_2000, 0x1000);
        const COUNT: u32 = 0x0120_2ffc;
        e.mem.set_u32(COUNT, 0);
        e.register(NEW_PASS, |e, a| {
            let count = e.mem.u32(COUNT);
            assert_eq!(a[0], 0x0120_2230 + 4 * count);
            e.mem.set_u32(COUNT, count + 1);
            e.mem.set_u32(a[0], a[0] ^ 0x5555_aaaa);
            Ret::default()
        });
        let slot_fn = 0x0e81_0d00u32;
        e.register(slot_fn, |e, a| {
            assert_eq!(e.mem.u32(COUNT), 0x21);
            e.mem.set_u32(a[0] + 4, 0x1357_2468);
            Ret::default()
        });
        let mut slots = vec![0u32; 0x160 / 4];
        slots[0x158 / 4] = slot_fn;
        e.put_vtable(SHADER_VTABLE, &slots);

        let this = e.mem.alloc(0x20);
        fill_sentinel(e, this, 0x20);
        e.mem.set_u32(this, SHADER_VTABLE);
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn shader_run_init_slots() {
    Diff::new(entry!(
        0x00c0_d1b0,
        unplaced_b_015::shader_run_init_slots(Ptr) -> u32
    ))
    .with(check)
    .setup(|e, _| {
        let mut slots = vec![0u32; 0x174 / 4];
        for (idx, off) in [0x15cu32, 0x160, 0x164, 0x168, 0x16c, 0x170]
            .into_iter()
            .enumerate()
        {
            let f = 0x0e81_0d10 + (idx as u32) * 0x10;
            let bit = 1u32 << idx;
            e.register_double(f, move |e, a| {
                let prev = e.mem.u32(a[0] + 4);
                assert_eq!(prev, bit - 1);
                e.mem.set_u32(a[0] + 4, prev | bit);
                (0x9000 + idx as u32).into_ret()
            });
            slots[(off / 4) as usize] = f;
        }
        e.put_vtable(SHADER_VTABLE, &slots);

        let this = e.mem.alloc(0x20);
        fill_sentinel(e, this, 0x20);
        e.mem.set_u32(this, SHADER_VTABLE);
        e.mem.set_u32(this + 4, 0);
        vec![this]
    })
    .run()
    .assert_same();
}

fn setup_pass_world(e: &mut Engine, mode: u32) -> u32 {
    register_pass_doubles(e, false);
    for page in [
        0x011f_9000u32,
        0x011f_a000,
        0x011f_b000,
        0x011f_c000,
        0x011f_d000,
        0x0120_0000,
        0x0120_1000,
        0x0120_2000,
    ] {
        e.map(page, 0x1000);
    }
    e.mem.set_u32(0x011f_91b0, if mode == 0 { 1 } else { 0 });
    e.mem.set_u32(0x011f_9534, 0x7788_99aa);
    e.mem.set_u32(0x011f_9538, 0x6677_8899);
    e.mem.set_u32(0x011f_953c, 0x5566_7788);
    e.mem.set_u32(0x011f_9540, 0x4455_6677);

    // Program assignment increments the count at +4, so each program needs storage.
    for addr in (0x011f_da48u32..0x011f_dd88)
        .step_by(4)
        .chain((0x0120_0be8u32..0x0120_0ec0).step_by(4))
    {
        let program = make_ref_obj(e, 2);
        e.mem.set_u32(addr, program);
    }

    let stage_count = if mode == 0 { 0 } else { 16 };
    let with_rsg = mode != 0;
    let refs = if mode == 0 { 1 } else { 3 };

    // Populate pass globals 01202230..012023c8.
    let mut prev_pass = 0u32;
    for (i, addr) in (0x0120_2230u32..=0x0120_23c8).step_by(4).enumerate() {
        let p = if mode == 1 && i % 3 == 1 && prev_pass != 0 {
            prev_pass
        } else {
            let p = make_pass(e, stage_count, with_rsg, refs);
            if mode == 0 && i % 2 == 0 {
                let old_vs = make_ref_obj(e, 1);
                let old_ps = make_ref_obj(e, 2);
                e.mem.set_u32(p + 0x5c, old_vs);
                e.mem.set_u32(p + 0x44, old_ps);
            }
            p
        };
        prev_pass = p;
        e.mem.set_u32(addr, p);
    }

    // Populate pass globals 01200ec0..0120107c.
    for (i, addr) in (0x0120_0ec0u32..=0x0120_107c).step_by(4).enumerate() {
        let p = make_pass(e, stage_count, with_rsg, refs);
        if mode == 0 && i % 4 == 0 {
            let old = make_ref_obj(e, 1);
            e.mem.set_u32(p + 0x5c, old);
        }
        e.mem.set_u32(addr, p);
    }

    // Build `this` shader object (0x280 bytes) with distinct refcounted program pointers.
    let this = e.mem.alloc(0x280);
    fill_sentinel(e, this, 0x280);
    for off in (0x60u32..0x240).step_by(4) {
        let obj = make_ref_obj(e, 2);
        e.mem.set_u32(this + off, obj);
    }
    this
}

#[test]
fn lighting30_setup_copy_passes() {
    Diff::new(entry!(
        0x00c1_13b0,
        unplaced_b_015::lighting30_setup_copy_passes(Ptr)
    ))
    .with(check)
    .local_at(CREATE_NEW_STAGE, 0, 4)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| vec![setup_pass_world(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn lighting30_setup_three_stage_pass() {
    Diff::new(entry!(
        0x00c1_1790,
        unplaced_b_015::lighting30_setup_three_stage_pass(Ptr)
    ))
    .with(check)
    .local_at(CREATE_NEW_STAGE, 0, 4)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| vec![setup_pass_world(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn shader_table_at() {
    Diff::new(entry!(
        0x00c1_63a0,
        unplaced_b_015::shader_table_at(u32) -> u32
    ))
    .with(check)
    .inputs(&[Input::Of(&[0, 1, 0x42, 0xcf, 0xd0, 0x100, u32::MAX])])
    .setup(|e, c| {
        e.map(0x011f_d000, 0x1000);
        for i in 0..0xd0u32 {
            e.mem.set_u32(0x011f_da48 + 4 * i, 0x7000_0000 + i * 8);
        }
        vec![c.word(0)]
    })
    .run()
    .assert_same();
}

#[test]
fn set_world_bound_sphere() {
    Diff::new(entry!(
        0x00c1_a3b0,
        unplaced_b_015::set_world_bound_sphere(Ptr, u32, u32, u32, f32)
    ))
    .with(check)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0x3ebd_70a4, 0xbf4c_cccd, 0x4125_999a, 0x7f80_0001]),
    ])
    .setup(|e, c| {
        e.map(0x011f_4000, 0x1000);
        e.mem.set_u32(0x011f_426c, 0x3e99_999a);
        e.mem.set_u32(0x011f_4270, 0xbf19_999a);
        e.mem.set_u32(0x011f_4274, 0x402c_cccd);

        e.register(MEMORY_ALLOCATE, |e, a| {
            let p = e.mem.alloc(a[1]);
            fill_sentinel(e, p, a[1]);
            p.into_ret()
        });
        e.register(BOUND_SET_SLOT, |e, a| {
            e.mem.set_u32(a[0] + 0x20, a[1]);
            Ret::default()
        });
        let mut b_slots = vec![0u32; 0x7c / 4];
        b_slots[0x78 / 4] = BOUND_SET_SLOT;
        e.put_vtable(BOUND_VTABLE, &b_slots);

        let this = e.mem.alloc(0xe0);
        fill_sentinel(e, this, 0xe0);
        e.mem.set_u32(this, BOUND_VTABLE);
        let existing = if c.word(0) != 0 {
            let b = e.mem.alloc(0x10);
            fill_sentinel(e, b, 0x10);
            b
        } else {
            0
        };
        e.mem.set_u32(this + 0x20, existing);
        vec![this, 0x3f2e_147b, 0xbf98_51ec, 0x4049_0fdb, c.word(1)]
    })
    .run()
    .assert_same();
}

// ---- Large pass-initializer tests (8) --------------------------------------

#[test]
fn setup_lighting30_pass_table() {
    // 00c072c0 executes x87 `fadd st(0), st` on 0x0120_0458 -> test fractional floats + sNaN
    // across all 5 rounding control words!
    Diff::new(entry!(
        0x00c0_72c0,
        unplaced_b_015_passes::setup_lighting30_pass_table(Ptr)
    ))
    .with(check)
    .local_at(ASSIGN_PASS, 0, 4)
    .local_at(CREATE_NEW_STAGE, 0, 4)
    .inputs(&[
        Input::Of(&[0, 1]),
        Input::Of(&[0x3ebd_70a4, 0xbfde_147b, 0x3f80_0001, 0x7f80_0001]),
    ])
    .setup(|e, c| {
        let this = setup_pass_world(e, c.word(0));
        e.mem.set_u32(0x0120_0458, c.word(1));
        e.register(BUILD_CONST_MAPS, |e, a| {
            e.mem.set_u32(a[0] + 0x08, 0x72c0_6f80);
            Ret::default()
        });
        vec![this]
    })
    .run()
    .assert_same();
}

#[test]
fn setup_shadow_group_a() {
    Diff::new(entry!(
        0x00c0_d200,
        unplaced_b_015_passes::setup_shadow_group_a(Ptr)
    ))
    .with(check)
    .local_at(CREATE_NEW_STAGE, 0, 4)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| vec![setup_pass_world(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn setup_shadow_group_b() {
    Diff::new(entry!(
        0x00c0_e630,
        unplaced_b_015_passes::setup_shadow_group_b(Ptr)
    ))
    .with(check)
    .local_at(CREATE_NEW_STAGE, 0, 4)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| vec![setup_pass_world(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn setup_shadow_group_c() {
    Diff::new(entry!(
        0x00c0_fdc0,
        unplaced_b_015_passes::setup_shadow_group_c(Ptr)
    ))
    .with(check)
    .local_at(CREATE_NEW_STAGE, 0, 4)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| vec![setup_pass_world(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn setup_shadow_group_d() {
    Diff::new(entry!(
        0x00c1_1980,
        unplaced_b_015_passes::setup_shadow_group_d(Ptr)
    ))
    .with(check)
    .local_at(CREATE_NEW_STAGE, 0, 4)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| vec![setup_pass_world(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn setup_shadow_group_e() {
    Diff::new(entry!(
        0x00c1_24c0,
        unplaced_b_015_passes::setup_shadow_group_e(Ptr)
    ))
    .with(check)
    .local_at(CREATE_NEW_STAGE, 0, 4)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| vec![setup_pass_world(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn setup_shadow_group_f() {
    Diff::new(entry!(
        0x00c1_6400,
        unplaced_b_015_passes::setup_shadow_group_f(Ptr)
    ))
    .with(check)
    .local_at(CREATE_NEW_STAGE, 0, 4)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| vec![setup_pass_world(e, c.word(0))])
    .run()
    .assert_same();
}

#[test]
fn setup_shadow_group_g() {
    Diff::new(entry!(
        0x00c1_7510,
        unplaced_b_015_passes::setup_shadow_group_g(Ptr)
    ))
    .with(check)
    .local_at(CREATE_NEW_STAGE, 0, 4)
    .inputs(&[Input::Of(&[0, 1])])
    .setup(|e, c| vec![setup_pass_world(e, c.word(0))])
    .run()
    .assert_same();
}
