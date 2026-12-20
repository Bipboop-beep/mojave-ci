use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::{post_process, SHADER};

const EFFECT_CONSTRUCT_00BA4080: u32 = 0x00ba_4080;

const ARRAY_SET_SIZE_00A90180: u32 = 0x00a9_0180;

const VECTOR_CONSTRUCT_00EC782F: u32 = 0x00ec_782f;

fn engine(e: &mut Engine) {
    for target in [
        EFFECT_CONSTRUCT_00BA4080,
        ARRAY_SET_SIZE_00A90180,
        VECTOR_CONSTRUCT_00EC782F,
    ] {
        e.register(target, |_, a| a[0].into_ret());
    }
}

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const BS_SHADER_CONSTRUCT: u32 = 0x00be_2200;

const PASS_DELETE_00E80190: u32 = 0x00e8_0190;

const STAGE_DELETE_00E7ECD0: u32 = 0x00e7_ecd0;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const REFERENCE_DELETE: u32 = 0x0e70_0000;

const REFERENCE_VTABLE: u32 = 0x0e71_0000;

fn rig(e: &mut Engine) {
    e.register(IMPORT_INTERLOCKED_INCREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_add(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    e.register(IMPORT_INTERLOCKED_DECREMENT, |e, a| {
        let count = e.mem.u32(a[0]).wrapping_sub(1);
        e.mem.set_u32(a[0], count);
        count.into_ret()
    });
    e.register(VECTOR_CONSTRUCT, |e, a| {
        for index in 0..a[2] {
            e.mem.set_u32(a[0] + a[1] * index, 0);
        }
        Ret::default()
    });
    e.register(BS_SHADER_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(PASS_DELETE_00E80190, |_, _| Ret::default());
    e.register(STAGE_DELETE_00E7ECD0, |_, _| Ret::default());
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register(REFERENCE_DELETE, |_, _| Ret::default());
    e.put_vtable(REFERENCE_VTABLE, &[0, REFERENCE_DELETE]);
}

fn object(e: &mut Engine, count: u32) -> u32 {
    let object = e.mem.alloc(0x70);
    e.mem.set_u32(object, REFERENCE_VTABLE);
    e.mem.set_u32(object + 4, count);
    object
}

const TEXTURE_DESTRUCT_00BA3A00: u32 = 0x00ba_3a00;

const FIRST_FLAGS_011FEBD8: u32 = 0x011f_ebd8;

const FIRST_MASKS_011FCC80: u32 = 0x011f_cc80;

const SECOND_MASKS_011FC0A0: u32 = 0x011f_c0a0;

const GET_ACCUMULATOR_00B4F5C0: u32 = 0x00b4_f5c0;

const FALLBACK_011F95D4: u32 = 0x011f_95d4;

const ARRAY_SET_AT_00BA3AA0: u32 = 0x00ba_3aa0;

const EFFECT_DESTRUCT_00BA3D30: u32 = 0x00ba_3d30;

const MEMORY_DEALLOCATE_00AA4060: u32 = 0x00aa_4060;

const VECTOR_DESTRUCT_00EC5FCE: u32 = 0x00ec_5fce;

const ACTIVE_012023F0: u32 = 0x0120_23f0;

const SIZE_ARRAYS_00BA3F90: u32 = 0x00ba_3f90;

const PARAM_CONSTRUCT_00B8A9E0: u32 = 0x00b8_a9e0;

const PARAM_INIT_CONSTANT_MAP_00B8AB10: u32 = 0x00b8_ab10;

const PARAM_SET_PIXEL_CONSTANT_00B8A790: u32 = 0x00b8_a790;

const SET_INPUT_00BA3B10: u32 = 0x00ba_3b10;

const SET_INPUTS_00BA3B50: u32 = 0x00ba_3b50;

const SET_EFFECT_00BA3C70: u32 = 0x00ba_3c70;

const CONSTANT_012023F4: u32 = 0x0120_23f4;

const CONSTANT_012023F8: u32 = 0x0120_23f8;

const STRENGTH_01202400: u32 = 0x0120_2400;

const STRENGTH_0120240C: u32 = 0x0120_240c;

const TEXTURE_BORROW_00BA3840: u32 = 0x00ba_3840;

const TIME_011F940C: u32 = 0x011f_940c;

const DIVISOR_01012640: u32 = 0x0101_2640;

const FACTOR_0104EEA0: u32 = 0x0104_eea0;

const FACTOR_012023FC: u32 = 0x0120_23fc;

const CRT_COS_00EC9F70: u32 = 0x00ec_9f70;

const CRT_SIN_00ECA0A0: u32 = 0x00ec_a0a0;

const LEVEL_SOURCE_010162C0: u32 = 0x0101_62c0;

fn flags_rig(e: &mut Engine, pass: u32, first: u32, second: u32) -> (Vec<u32>,) {
    rig(e);
    e.map(0x011f_c000, 0x3000);
    let objects: Vec<u32> = (0..44)
        .map(|_| {
            let object = e.mem.alloc(0xc);
            e.mem.set_u8(object + 8, 0xcc);
            object
        })
        .collect();
    for (index, object) in objects.iter().enumerate() {
        e.mem
            .set_u32(FIRST_FLAGS_011FEBD8 + 4 * index as u32, *object);
    }
    e.mem.set_u32(FIRST_MASKS_011FCC80 + 4 * pass, first);
    e.mem.set_u32(SECOND_MASKS_011FC0A0 + 4 * pass, second);
    (objects,)
}

const PARAM_DELETE: u32 = 0x0e62_0000;

const PARAM_VTABLE: u32 = 0x0e63_0000;

fn effect_rig(e: &mut Engine) -> (u32, [u32; 4], [u32; 4]) {
    rig(e);
    for callee in [
        ARRAY_SET_AT_00BA3AA0,
        EFFECT_DESTRUCT_00BA3D30,
        MEMORY_DEALLOCATE_00AA4060,
        TEXTURE_DESTRUCT_00BA3A00,
        VECTOR_DESTRUCT_00EC5FCE,
        PARAM_DELETE,
        TEXTURE_BORROW_00BA3840,
    ] {
        e.register(callee, |_, _| Ret::default());
    }
    e.put_vtable(PARAM_VTABLE, &[PARAM_DELETE]);
    let this = e.mem.alloc(0x80);
    let params_list = e.mem.alloc(0x10);
    let mut params = [0u32; 4];
    for index in [0usize, 1, 3] {
        let param = e.mem.alloc(8);
        e.mem.set_u32(param, PARAM_VTABLE);
        e.mem.set_u32(params_list + 4 * index as u32, param);
        params[index] = param;
    }
    e.mem.set_u32(this + 0x1c, params_list);
    let textures_list = e.mem.alloc(0x10);
    let mut textures = [0u32; 4];
    for index in [2usize, 3] {
        let texture = e.mem.alloc(0x10);
        e.mem.set_u32(textures_list + 4 * index as u32, texture);
        textures[index] = texture;
    }
    e.mem.set_u32(this + 0x2c, textures_list);
    (this, params, textures)
}

fn setup_rig(e: &mut Engine) -> (u32, u32) {
    rig(e);
    for page in [0x0120_2000u32, 0x0e64_0000] {
        e.map(page, 0x1000);
    }
    e.mem.write(0x0e64_0000, &[0xcc; 0x1000]);
    e.set_global(CONSTANT_012023F4, 0.5f32);
    e.set_global(CONSTANT_012023F8, 0x7f80_0004u32);
    let mut next = 0x0e64_0000u32;
    e.register_double(PARAM_CONSTRUCT_00B8A9E0, move |_, _| {
        next += 0x100;
        next.into_ret()
    });
    for callee in [
        SIZE_ARRAYS_00BA3F90,
        ARRAY_SET_SIZE_00A90180,
        PARAM_INIT_CONSTANT_MAP_00B8AB10,
        PARAM_SET_PIXEL_CONSTANT_00B8A790,
        SET_EFFECT_00BA3C70,
        ARRAY_SET_AT_00BA3AA0,
        SET_INPUT_00BA3B10,
        SET_INPUTS_00BA3B50,
    ] {
        e.register(callee, |_, _| Ret::default());
    }
    let this = e.mem.alloc(0x80);
    let manager = e.mem.alloc(0x10);
    let effects = e.mem.alloc(0x100);
    for offset in (0..0x100u32).step_by(4) {
        e.mem.set_u32(effects + offset, 0x0e65_0000 + offset);
    }
    e.mem.set_u32(manager + 8, effects);
    (this, manager)
}

const TEXTURE_011F9510: u32 = 0x011f_9510;

const RENDERER_011F9508: u32 = 0x011f_9508;

const TWO_TO_32_01099378: u32 = 0x0109_9378;

const CURRENT_PASS_0126F74C: u32 = 0x0126_f74c;

const STAGE_CALL_00E7DE90: u32 = 0x00e7_de90;

const SET_FILTER_MODE_00E7DEF0: u32 = 0x00e7_def0;

const PASS_TYPE_011F91E4: u32 = 0x011f_91e4;

const RENDERING_011F91E0: u32 = 0x011f_91e0;

const LIGHT_COUNT_00B704B0: u32 = 0x00b7_04b0;

const RENDERED_TEXTURE_GET_TEXTURE: u32 = 0x004b_c320;

const TEXTURE_RETURN_00BA39A0: u32 = 0x00ba_39a0;

fn stage_rig(e: &mut Engine) -> (Vec<u32>, u32) {
    for addr in [STAGE_CALL_00E7DE90, SET_FILTER_MODE_00E7DEF0] {
        e.register(addr, |_, _| Ret::default());
    }
    for page in [0x011f_9000u32, 0x0126_f000] {
        e.map(page, 0x1000);
    }
    let stages: Vec<u32> = (0..3).map(|_| e.mem.alloc(0x10)).collect();
    let array = e.mem.alloc(0xc);
    for (i, s) in stages.iter().enumerate() {
        e.mem.set_u32(array + 4 * i as u32, *s);
    }
    let pass = e.mem.alloc(0x30);
    e.mem.set_u32(pass + 0x24, array);
    e.set_global(CURRENT_PASS_0126F74C, pass);
    let property = vobject(e, 0xb8, &[(0xe0, 9)]);
    for offset in [0xacu32, 0xb0] {
        let textures = e.mem.alloc(4);
        e.mem.set_u32(property + offset, textures);
    }
    let first = e.mem.u32(property + 0xac);
    e.mem.set_u32(first, 0xac00);
    e.set_global(TEXTURE_011F9510, 0x9510u32);
    (stages, property)
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::render::RENDER)
        .family_with_doubles(&engine_typed::scene::SCENE)
        .family_with_doubles(&engine_typed::scene_node::SCENE_NODE)
}
#[test]
fn construct() {
    Diff::new(entry!(0x00c0_33c0, post_process::construct(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let this = e.mem.alloc(0x68);
            e.mem.write(this, &[0xcc; 0x68]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn construct_pair() {
    Diff::new(entry!(0x00c0_3810, post_process::construct_pair(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let this = e.mem.alloc(0x7c);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn set_masks() {
    Diff::new(entry!(0x00c0_2f70, post_process::set_masks(u32)))
        .with(check)
        .setup(|e, _| {
            let (_objects,) = flags_rig(e, 5, 0b1010, 0x0040_0002);
            e.mem.set_u32(FIRST_FLAGS_011FEBD8 + 4 * 2, 0);
            args![5u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn select_pass() {
    Diff::new(entry!(0x00c0_2ce0, post_process::select_pass(u32)))
        .with(check)
        .inputs(&[Input::Of(&[0xc1, 0xc2])])
        .setup(|e, c| {
            flags_rig(e, c.word(0), 0, 0);
            vec![c.word(0)]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c0_2ce0, post_process::select_pass(u32)))
        .with(check)
        .setup(|e, _| {
            let (_objects,) = flags_rig(e, 0x10, 0, 0xffff_ffff);
            args![0x10u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn update_accumulator() {
    Diff::new(entry!(0x00c0_2f30, post_process::update_accumulator(u32, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.map(0x011f_9000, 0x1000);
            e.set_global(FALLBACK_011F95D4, 0x4444u32);
            let accumulator = e.mem.alloc(0x198);
            e.register_double(GET_ACCUMULATOR_00B4F5C0, move |_, _| accumulator.into_ret());
            e.put_vtable(0x0e60_0000, &[0; 0x3e]);
            e.mem.set_u32(0x0e60_0000 + 0xf4, 0x0e61_00f4);
            e.register(0x0e61_00f4, |_, _| Ret::default());
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, 0x0e60_0000);
            args![object, 9u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c0_2f30, post_process::update_accumulator(u32, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.map(0x011f_9000, 0x1000);
            e.set_global(FALLBACK_011F95D4, 0x4444u32);
            let accumulator = e.mem.alloc(0x198);
            e.register_double(GET_ACCUMULATOR_00B4F5C0, move |_, _| accumulator.into_ret());
            e.put_vtable(0x0e60_0000, &[0; 0x3e]);
            e.mem.set_u32(0x0e60_0000 + 0xf4, 0x0e61_00f4);
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, 0x0e60_0000);
            e.register(0x0e61_00f4, |_, _| 0x77u32.into_ret());
            args![object, 9u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn active() {
    Diff::new(entry!(0x00c0_36b0, post_process::active(Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            e.map(0x0120_2000, 0x1000);
            e.set_global(ACTIVE_012023F0, 1u8);
            args![0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c0_36b0, post_process::active(Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            e.map(0x0120_2000, 0x1000);
            e.set_global(ACTIVE_012023F0, 1u8);
            e.set_global(STRENGTH_0120240C, 0.5f32);
            args![0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c0_36b0, post_process::active(Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            e.map(0x0120_2000, 0x1000);
            e.set_global(ACTIVE_012023F0, 1u8);
            e.set_global(STRENGTH_0120240C, f32::NAN);
            e.set_global(STRENGTH_01202400, 0.25f32);
            args![0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c0_36b0, post_process::active(Ptr) -> u32))
        .with(check)
        .setup(|e, _| {
            e.map(0x0120_2000, 0x1000);
            e.set_global(ACTIVE_012023F0, 1u8);
            e.set_global(STRENGTH_0120240C, f32::NAN);
            e.set_global(STRENGTH_01202400, -1.0f32);
            args![0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn destroy() {
    Diff::new(entry!(0x00c0_3270, post_process::destroy(Ptr)))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let (this, _, _) = effect_rig(e);
            if c.word(0) < 2 {
                let params = e.mem.u32(this + 0x1c);
                e.mem.set_u32(params + 4 * c.word(0), 0);
            }
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn destroy_pair() {
    Diff::new(entry!(0x00c0_3580, post_process::destroy_pair(Ptr)))
        .with(check)
        .inputs(&[Input::Of(&[0, 1, 2])])
        .setup(|e, c| {
            let (this, _, _) = effect_rig(e);
            if c.word(0) < 2 {
                let params = e.mem.u32(this + 0x1c);
                let textures = e.mem.u32(this + 0x2c);
                e.mem.set_u32(params + 4 + 8 * c.word(0), 0);
                e.mem.set_u32(textures + 8 + 4 * c.word(0), 0);
            }
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn borrow_pair() {
    Diff::new(entry!(0x00c0_36f0, post_process::borrow_pair(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            let (this, _, _) = effect_rig(e);
            let writes = e.mem.alloc(16);
            e.register_double(ARRAY_SET_AT_00BA3AA0, move |e, a| {
                let value = e.mem.u32(a[2]);
                e.mem.set_u32(writes + 4 * a[1], value);
                Ret::default()
            });
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn setup() {
    Diff::new(entry!(0x00c0_3410, post_process::setup(Ptr, u32, u32)))
        .with(check)
        .setup(|e, _| {
            let (this, manager) = setup_rig(e);
            args![this, manager, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn setup_pair() {
    Diff::new(entry!(0x00c0_38b0, post_process::setup_pair(Ptr, u32, u32)))
        .with(check)
        .setup(|e, _| {
            let (this, manager) = setup_rig(e);
            args![this, manager, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn update_pair() {
    Diff::new(entry!(0x00c0_3740, post_process::update_pair(Ptr, u32) -> bool))
        .with(check)
        .setup(|e, _| {
            rig(e);
            for page in [
                0x011f_9000u32,
                0x0101_2000,
                0x0104_e000,
                0x0120_2000,
                0x0101_6000,
                0x0120_0000,
            ] {
                e.map(page, 0x1000);
            }
            e.set_global(TIME_011F940C, 3.0f32);
            e.set_global(DIVISOR_01012640, 2.0f64);
            e.set_global(FACTOR_0104EEA0, 0.5f64);
            e.set_global(STRENGTH_0120240C, 2.0f32);
            e.set_global(FACTOR_012023FC, 0.25f32);
            e.set_global(STRENGTH_01202400, 4.0f32);
            e.set_global(LEVEL_SOURCE_010162C0, 0x7f80_0006u32);
            e.register(CRT_COS_00EC9F70, |_, a| Ret {
                st0: f64::take(a, &mut 0) + 0.25,
                ..Ret::default()
            });
            e.register(CRT_SIN_00ECA0A0, |_, a| Ret {
                st0: f64::take(a, &mut 0) - 0.25,
                ..Ret::default()
            });
            e.register(PARAM_SET_PIXEL_CONSTANT_00B8A790, |_, _| Ret::default());
            let this = e.mem.alloc(0x80);
            let params = e.mem.alloc(0x10);
            e.mem.set_u32(params + 0xc, 0x0e66_0000);
            e.mem.set_u32(this + 0x1c, params);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn inverse_size() {
    Diff::new(entry!(0x00c0_2d40, post_process::inverse_size(Ptr) -> f32))
        .with(check)
        .setup(|e, _| {
            e.map(0x011f_9000, 0x1000);
            e.map(0x0109_9000, 0x1000);
            e.set_global(TWO_TO_32_01099378, 4_294_967_296.0f32);
            let counter = vobject(e, 8, &[(0x90, 4)]);
            let renderer = vobject(e, 8, &[(0xc8, counter)]);
            e.set_global(RENDERER_011F9508, renderer);
            let this = e.mem.alloc(0x60);
            e.mem.set_f32(this + 0x5c, 10.0);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00c0_2d40, post_process::inverse_size(Ptr) -> f32))
        .with(check)
        .setup(|e, _| {
            e.map(0x011f_9000, 0x1000);
            e.map(0x0109_9000, 0x1000);
            e.set_global(TWO_TO_32_01099378, 4_294_967_296.0f32);
            let counter = vobject(e, 8, &[(0x90, 4)]);
            let renderer = vobject(e, 8, &[(0xc8, counter)]);
            let this = e.mem.alloc(0x60);
            let counter = vobject(e, 8, &[(0x90, 0x8000_0000)]);
            let renderer = vobject(e, 8, &[(0xc8, counter)]);
            e.set_global(RENDERER_011F9508, renderer);
            e.mem.set_f32(this + 0x5c, 2_147_483_648.0);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn clear_stages() {
    Diff::new(entry!(
        0x00c0_2e20,
        post_process::clear_stages(Ptr, u32, u32)
    ))
    .with(check)
    .inputs(&[Input::Of(&[
        0x1bc, 0x1bd, 0x1c3, 0x1c4, 0x1c5, 0x1c7, 0x1c8, 0x1cb, 0x1cc, 0x1e1, 0x1e2, 0x2d7, 0x2d8,
        0x2ef, 0x2f0,
    ])])
    .setup(|e, c| {
        let (_stages, property) = stage_rig(e);
        args![0u32, c.word(0), property].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c0_2e20,
        post_process::clear_stages(Ptr, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        let (_stages, property) = stage_rig(e);
        e.set_global(PASS_TYPE_011F91E4, 0x1c4u32);
        e.register(LIGHT_COUNT_00B704B0, |_, _| 0x0001_0002u32.into_ret());
        e.register(RENDERED_TEXTURE_GET_TEXTURE, |_, _| 0x5555u32.into_ret());
        let object = e.mem.alloc(0x110);
        e.mem.set_u8(object + 0xec, 1);
        e.mem.set_u32(object + 0x10c, 0x10c0);
        let holder = e.mem.alloc(4);
        e.mem.set_u32(holder, object);
        let rendering = e.mem.alloc(0x10);
        e.mem.set_u32(rendering + 0xc, holder);
        e.mem.set_u8(rendering + 9, 1);
        e.set_global(RENDERING_011F91E0, rendering);
        args![0u32, 0x100u32, property].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00c0_2e20,
        post_process::clear_stages(Ptr, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        let (_stages, property) = stage_rig(e);
        e.set_global(PASS_TYPE_011F91E4, 0x1c4u32);
        e.register(RENDERED_TEXTURE_GET_TEXTURE, |_, _| 0x5555u32.into_ret());
        let object = e.mem.alloc(0x110);
        e.mem.set_u8(object + 0xec, 1);
        e.mem.set_u32(object + 0x10c, 0x10c0);
        let holder = e.mem.alloc(4);
        e.mem.set_u32(holder, object);
        let rendering = e.mem.alloc(0x10);
        e.mem.set_u32(rendering + 0xc, holder);
        e.mem.set_u8(rendering + 9, 1);
        e.set_global(RENDERING_011F91E0, rendering);
        e.register(LIGHT_COUNT_00B704B0, |_, _| 0u32.into_ret());
        args![0u32, 0x100u32, property].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn return_texture() {
    Diff::new(entry!(0x00c0_3260, post_process::return_texture(Ptr)))
        .with(check)
        .setup(|e, _| {
            for callee in [
                TEXTURE_RETURN_00BA39A0,
                TEXTURE_BORROW_00BA3840,
                PARAM_SET_PIXEL_CONSTANT_00B8A790,
            ] {
                e.register(callee, |_, _| Ret::default());
            }
            e.map(0x0120_2000, 0x1000);
            e.map(0x011a_e000, 0x1000);
            e.register(ARRAY_SET_AT_00BA3AA0, |e, a| {
                let value = e.mem.u32(a[2]);
                e.mem.set_u32(a[0] + 0x40, value);
                Ret::default()
            });
            let this = e.mem.alloc(0x80);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn borrow() {
    Diff::new(entry!(0x00c0_3390, post_process::borrow(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            for callee in [
                TEXTURE_RETURN_00BA39A0,
                TEXTURE_BORROW_00BA3840,
                PARAM_SET_PIXEL_CONSTANT_00B8A790,
            ] {
                e.register(callee, |_, _| Ret::default());
            }
            e.map(0x0120_2000, 0x1000);
            e.map(0x011a_e000, 0x1000);
            e.register(ARRAY_SET_AT_00BA3AA0, |e, a| {
                let value = e.mem.u32(a[2]);
                e.mem.set_u32(a[0] + 0x40, value);
                Ret::default()
            });
            let this = e.mem.alloc(0x80);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn update() {
    Diff::new(entry!(0x00c0_3350, post_process::update(Ptr, u32) -> bool))
        .with(check)
        .setup(|e, _| {
            for callee in [
                TEXTURE_RETURN_00BA39A0,
                TEXTURE_BORROW_00BA3840,
                PARAM_SET_PIXEL_CONSTANT_00B8A790,
            ] {
                e.register(callee, |_, _| Ret::default());
            }
            e.map(0x0120_2000, 0x1000);
            e.map(0x011a_e000, 0x1000);
            e.register(ARRAY_SET_AT_00BA3AA0, |e, a| {
                let value = e.mem.u32(a[2]);
                e.mem.set_u32(a[0] + 0x40, value);
                Ret::default()
            });
            let this = e.mem.alloc(0x80);
            let parameters = e.mem.alloc(8);
            e.mem.set_u32(parameters + 4, 0x44);
            e.mem.set_u32(this + 0x1c, parameters);
            e.set_global(CONSTANT_012023F4, 1.5f32);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
}

pub(super) fn vobject(e: &mut Engine, size: u32, answers: &[(u32, u32)]) -> u32 {
    let vtable = e.mem.alloc(0x400);
    for slot in (0..0x400).step_by(4) {
        let target = 0x4000_0000 + vtable + slot;
        e.mem.set_u32(vtable + slot, target);
        let answer = answers
            .iter()
            .find(|(s, _)| *s == slot)
            .map_or(0, |(_, word)| *word);
        e.register_double(target, move |_, _| answer.into_ret());
    }
    let object = e.mem.alloc(size.max(4));
    e.mem.set_u32(object, vtable);
    object
}
