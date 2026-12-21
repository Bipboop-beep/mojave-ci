use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{hdr, SHADER};

const EFFECT_CONSTRUCT_00BA4080: u32 = 0x00ba_4080;

const ARRAY_SET_SIZE_00A90180: u32 = 0x00a9_0180;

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

const ARRAY_SET_AT_00BA3AA0: u32 = 0x00ba_3aa0;

const EFFECT_DESTRUCT_00BA3D30: u32 = 0x00ba_3d30;

const ADAPTED_LIGHT_012005A4: u32 = 0x0120_05a4;

const TEXTURE_GET_TEXTURE_00BA3780: u32 = 0x00ba_3780;

const TEXTURE_RETURN_RENDERED_00BA39A0: u32 = 0x00ba_39a0;

const TEXTURE_CLEAR_00BA38B0: u32 = 0x00ba_38b0;

const SIZE_ARRAYS_00BA3F90: u32 = 0x00ba_3f90;

const RENDERER_011F4748: u32 = 0x011f_4748;

const FLAG_011F941F: u32 = 0x011f_941f;

const FLAG_011F9420: u32 = 0x011f_9420;

const PARAM_CONSTRUCT_00B8A9E0: u32 = 0x00b8_a9e0;

const PARAM_INIT_CONSTANT_MAP_00B8AB10: u32 = 0x00b8_ab10;

const PARAM_SET_UP_00B8A7C0: u32 = 0x00b8_a7c0;

const PARAM_CONSTANTS_00B8A8B0: u32 = 0x00b8_a8b0;

const SET_EFFECT_00BA3C70: u32 = 0x00ba_3c70;

const TEXTURE_BORROW_00BA3840: u32 = 0x00ba_3840;

const TEXTURE_GET_RENDERED_00BA3770: u32 = 0x00ba_3770;

const TEXTURE_SET_TEXTURE_00BA37A0: u32 = 0x00ba_37a0;

const TEXTURE_SET_BORROWED_00BA3750: u32 = 0x00ba_3750;

const TEXTURE_ASSIGN_00BA3940: u32 = 0x00ba_3940;

const TEXTURE_DESTRUCT_00BA3A00: u32 = 0x00ba_3a00;

const EFFECT_SET_TEXTURE_00BA3CB0: u32 = 0x00ba_3cb0;

const PARAM_SET_TEX_OFFSET_00B8A6E0: u32 = 0x00b8_a6e0;

const PARAM_SET_PIXEL_CONSTANT_00B8A790: u32 = 0x00b8_a790;

const GET_SHADER_00B55560: u32 = 0x00b5_5560;

const DEBUG_SET_TEXTURE_00BD22C0: u32 = 0x00bd_22c0;

const MANAGER_BORROW_00B6D5E0: u32 = 0x00b6_d5e0;

const FTOL_00EC62C0: u32 = 0x00ec_62c0;

const TEXTURE_MANAGER_011F91A8: u32 = 0x011f_91a8;

const D3D_RENDERER_011F9508: u32 = 0x011f_9508;

const IMAGE_SPACE_MANAGER_011F91AC: u32 = 0x011f_91ac;

const DEBUG_TEXTURES_012005A0: u32 = 0x0120_05a0;

const FLAG_012005A2: u32 = 0x0120_05a2;

const TWO_TO_32_01099378: u32 = 0x0109_9378;

const PARAM_DELETE: u32 = 0x0e10_0000;

const PARAM_VTABLE: u32 = 0x0e11_0000;

const RENDERER_SLOTS: u32 = 0x0e12_0000;

const DEVICE_SLOTS: u32 = 0x0e13_0000;

fn setup_rig(e: &mut Engine, picked: u8, aniso: u8, answer: u32) -> (u32, u32) {
    rig(e);
    e.map(0x011f_4000, 0x1000);
    e.map(0x011f_9000, 0x1000);
    e.set_global(FLAG_011F941F, picked);
    e.set_global(FLAG_011F9420, aniso);
    let renderer = e.mem.alloc(8);
    let device = e.mem.alloc(8);
    e.put_vtable(RENDERER_SLOTS, &[0; 0x33]);
    e.mem
        .set_u32(RENDERER_SLOTS + 0xc8, RENDERER_SLOTS + 0x1000);
    e.put_vtable(DEVICE_SLOTS, &[0; 0x24]);
    e.mem.set_u32(DEVICE_SLOTS + 0x8c, DEVICE_SLOTS + 0x1000);
    e.mem.set_u32(renderer, RENDERER_SLOTS);
    e.mem.set_u32(device, DEVICE_SLOTS);
    e.register_double(RENDERER_SLOTS + 0x1000, move |_, _| device.into_ret());
    e.register_double(DEVICE_SLOTS + 0x1000, move |_, _| answer.into_ret());
    e.set_global(RENDERER_011F4748, renderer);
    let mut next = 0x0e40_0000u32;
    e.register_double(PARAM_CONSTRUCT_00B8A9E0, move |_, _| {
        next += 0x100;
        next.into_ret()
    });
    for callee in [
        SIZE_ARRAYS_00BA3F90,
        ARRAY_SET_SIZE_00A90180,
        PARAM_INIT_CONSTANT_MAP_00B8AB10,
        PARAM_SET_UP_00B8A7C0,
        PARAM_CONSTANTS_00B8A8B0,
        SET_EFFECT_00BA3C70,
        ARRAY_SET_AT_00BA3AA0,
    ] {
        e.register(callee, |_, _| Ret::default());
    }
    e.map(0x0e40_0000, 0x1000);
    e.mem.write(0x0e40_0000, &[0xcc; 0x1000]);
    let this = e.mem.alloc(0x70);
    let manager = e.mem.alloc(0x10);
    let effects = e.mem.alloc(0x120);
    for offset in (0..0x120u32).step_by(4) {
        e.mem.set_u32(effects + offset, 0x0e50_0000 + offset);
    }
    e.mem.set_u32(manager + 8, effects);
    (this, manager)
}

const TEXTURE_VTABLE: u32 = 0x0e14_0000;

const TEXTURE_WIDTH: u32 = 0x0e15_0094;

const TEXTURE_HEIGHT: u32 = 0x0e15_0098;

const EFFECT_VTABLE: u32 = 0x0e16_0000;

const EFFECT_RENDER: u32 = 0x0e17_0004;

const HDR_VTABLE: u32 = 0x0e18_0000;

const HDR_UPDATE: u32 = 0x0e19_001c;

const DEVICE_STATE: u32 = 0x0e1a_0114;

fn texture(e: &mut Engine, width: u32, height: u32) -> u32 {
    let texture = e.mem.alloc(0x10);
    e.mem.set_u32(texture, TEXTURE_VTABLE);
    e.mem.set_u32(texture + 8, width);
    e.mem.set_u32(texture + 0xc, height);
    texture
}

fn effect(e: &mut Engine) -> u32 {
    let effect = e.mem.alloc(0x40);
    e.mem.set_u32(effect, EFFECT_VTABLE);
    let inputs = e.mem.alloc(8);
    let holder = e.mem.alloc(0x10);
    e.mem.set_u32(inputs + 4, holder);
    e.mem.set_u32(effect + 0x2c, inputs);
    effect
}

fn hdr_rig(e: &mut Engine, source: (u32, u32), first_target: (u32, u32), level: f32) -> u32 {
    rig(e);
    for page in [
        0x011f_4000u32,
        0x011f_9000,
        0x0120_0000,
        0x011a_d000,
        0x0109_9000,
    ] {
        e.map(page, 0x1000);
    }
    e.set_global(TWO_TO_32_01099378, 4_294_967_296.0f32);
    e.put_vtable(TEXTURE_VTABLE, &[0; 0x27]);
    e.mem.set_u32(TEXTURE_VTABLE + 0x94, TEXTURE_WIDTH);
    e.mem.set_u32(TEXTURE_VTABLE + 0x98, TEXTURE_HEIGHT);
    e.register(TEXTURE_WIDTH, |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register(TEXTURE_HEIGHT, |e, a| e.mem.u32(a[0] + 0xc).into_ret());
    e.put_vtable(EFFECT_VTABLE, &[0, EFFECT_RENDER]);
    e.register(EFFECT_RENDER, |_, _| Ret::default());
    let mut slots = vec![0u32; 8];
    slots[7] = HDR_UPDATE;
    e.put_vtable(HDR_VTABLE, &slots);
    e.register(HDR_UPDATE, |_, _| 0x0000_0100u32.into_ret());
    let mut device_slots = vec![0u32; 0x46];
    device_slots[0x45] = DEVICE_STATE;
    e.put_vtable(0x0e1b_0000, &device_slots);
    e.register(DEVICE_STATE, |_, _| Ret::default());
    let device = e.mem.alloc(8);
    e.mem.set_u32(device, 0x0e1b_0000);
    let renderer = e.mem.alloc(0x290);
    e.mem.set_u32(renderer + 0x288, device);
    e.set_global(RENDERER_011F4748, renderer);
    e.set_global(TEXTURE_MANAGER_011F91A8, 0x0e1c_0000u32);
    e.set_global(D3D_RENDERER_011F9508, 0x0e1d_0000u32);
    let textures = [
        texture(e, first_target.0, first_target.1),
        texture(e, 2, 2),
        texture(e, 64, 64),
    ];
    e.register_double(TEXTURE_BORROW_00BA3840, move |e, a| {
        e.mem.set_u32(a[0] + 4, textures[a[1] as usize]);
        Ret::default()
    });
    e.register(TEXTURE_GET_TEXTURE_00BA3780, |e, a| {
        e.mem.u32(a[0] + 4).into_ret()
    });
    e.register(TEXTURE_GET_RENDERED_00BA3770, |e, a| {
        e.mem.u32(a[0] + 4).into_ret()
    });
    e.register(TEXTURE_SET_TEXTURE_00BA37A0, |e, a| {
        e.mem.set_u32(a[0] + 4, a[1]);
        Ret::default()
    });
    e.register(TEXTURE_ASSIGN_00BA3940, |e, a| {
        let texture = e.mem.u32(a[1] + 4);
        e.mem.set_u32(a[0] + 4, texture);
        a[0].into_ret()
    });
    e.register(MANAGER_BORROW_00B6D5E0, |e, a| {
        let borrowed = e.mem.alloc(0x10);
        e.mem.set_u32(borrowed, TEXTURE_VTABLE);
        e.mem.set_u32(borrowed + 8, a[2]);
        e.mem.set_u32(borrowed + 0xc, a[3]);
        borrowed.into_ret()
    });
    e.register(FTOL_00EC62C0, |_, a| {
        let value = f64::take(a, &mut 0);
        engine_core::x87::fistp_chop(value).into_ret()
    });
    e.register(GET_SHADER_00B55560, |_, _| 0x0e1e_0000u32.into_ret());
    for callee in [
        TEXTURE_RETURN_RENDERED_00BA39A0,
        TEXTURE_SET_BORROWED_00BA3750,
        TEXTURE_DESTRUCT_00BA3A00,
        EFFECT_SET_TEXTURE_00BA3CB0,
        PARAM_SET_TEX_OFFSET_00B8A6E0,
        PARAM_SET_PIXEL_CONSTANT_00B8A790,
        DEBUG_SET_TEXTURE_00BD22C0,
    ] {
        e.register(callee, |_, _| Ret::default());
    }
    let this = e.mem.alloc(0x70);
    e.mem.set_u32(this, HDR_VTABLE);
    let effects: Vec<u32> = (0..13).map(|_| effect(e)).collect();
    let list = e.mem.alloc(13 * 4);
    let params = e.mem.alloc(13 * 4);
    for (index, effect) in effects.iter().enumerate() {
        e.mem.set_u32(list + 4 * index as u32, *effect);
        e.mem.set_u32(
            params + 4 * index as u32,
            0x0e70_0000 + 0x100 * index as u32,
        );
    }
    e.mem.set_u32(this + 0xc, list);
    e.mem.set_u32(this + 0x1c, params);
    let inputs = e.mem.alloc(8);
    let first_input = e.mem.alloc(0x10);
    let second_input = e.mem.alloc(0x10);
    let source = texture(e, source.0, source.1);
    e.mem.set_u32(second_input + 4, source);
    e.mem.set_u32(inputs, first_input);
    e.mem.set_u32(inputs + 4, second_input);
    e.mem.set_u32(this + 0x2c, inputs);
    let data = e.mem.alloc(0x20);
    e.mem.set_f32(data + 4, level);
    e.mem.set_f32(data + 0x18, 6.5);
    e.mem.set_f32(data + 0x1c, 7.5);
    e.mem.set_u32(this + 0x6c, data);
    let manager = e.mem.alloc(0x10);
    let levels: Vec<u32> = (0..7).map(|_| effect(e)).collect();
    let level_list = e.mem.alloc(0x5c + 7 * 4);
    for (index, effect) in levels.iter().enumerate() {
        e.mem.set_u32(level_list + 0x5c + 4 * index as u32, *effect);
    }
    e.mem.set_u32(manager + 8, level_list);
    e.set_global(IMAGE_SPACE_MANAGER_011F91AC, manager);
    this
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::scene::SCENE)
}
#[test]
fn construct() {
    Diff::new(entry!(0x00ba_d500, hdr::construct(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            e.register(EFFECT_CONSTRUCT_00BA4080, |_, a| a[0].into_ret());
            e.register(ARRAY_SET_SIZE_00A90180, |_, a| a[0].into_ret());
            let this = e.mem.alloc(0x70);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn destroy() {
    Diff::new(entry!(0x00ba_d400, hdr::destroy(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.register(ARRAY_SET_AT_00BA3AA0, |_, _| Ret::default());
            e.register(EFFECT_DESTRUCT_00BA3D30, |_, _| Ret::default());
            e.register(PARAM_DELETE, |_, _| Ret::default());
            e.put_vtable(PARAM_VTABLE, &[PARAM_DELETE]);
            let this = e.mem.alloc(0x70);
            let params = e.mem.alloc(0xd * 4);
            let first = e.mem.alloc(8);
            let last = e.mem.alloc(8);
            e.mem.set_u32(first, PARAM_VTABLE);
            e.mem.set_u32(last, PARAM_VTABLE);
            e.mem.set_u32(params, first);
            e.mem.set_u32(params + 0xc * 4, last);
            e.mem.set_u32(this + 0x1c, params);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn clear_adapted_light() {
    Diff::new(entry!(0x00ba_d4a0, hdr::clear_adapted_light()))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.register(TEXTURE_RETURN_RENDERED_00BA39A0, |_, _| Ret::default());
            e.register(TEXTURE_CLEAR_00BA38B0, |_, _| Ret::default());
            e.register(TEXTURE_GET_TEXTURE_00BA3780, |_, _| Ret::default());
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_d4a0, hdr::clear_adapted_light()))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.register(TEXTURE_RETURN_RENDERED_00BA39A0, |_, _| Ret::default());
            e.register(TEXTURE_CLEAR_00BA38B0, |_, _| Ret::default());
            e.register(TEXTURE_GET_TEXTURE_00BA3780, |_, _| 0x55u32.into_ret());
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn setup() {
    Diff::new(entry!(0x00ba_d580, hdr::setup(Ptr, u32, u32)))
        .with(check)
        .setup(|e, _| {
            let (this, manager) = setup_rig(e, 0, 0, 0);
            args![this, manager, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_d580, hdr::setup(Ptr, u32, u32)))
        .with(check)
        .setup(|e, _| {
            let (this, manager) = setup_rig(e, 1, 1, 0x500);
            args![this, manager, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_d580, hdr::setup(Ptr, u32, u32)))
        .with(check)
        .setup(|e, _| {
            let (this, manager) = setup_rig(e, 1, 1, 0x501);
            args![this, manager, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn render() {
    for level in [-2.25f32, 3.7, 9.5] {
        Diff::new(entry!(0x00ba_db90, hdr::render(Ptr, u32, u32, u32, u32)))
            .with(check)
            .setup(move |e, _| {
                let this = hdr_rig(e, (8, 2), (4, 4), level);

                e.set_global(FLAG_011F941F, 1u8);

                args![this, 0x6000u32, 0x7000u32, 0x8000u32, 0u32].to_vec()
            })
            .run()
            .assert_same();
    }
    Diff::new(entry!(0x00ba_db90, hdr::render(Ptr, u32, u32, u32, u32)))
        .with(check)
        .setup(|e, _| {
            let this = hdr_rig(e, (8, 8), (16, 16), 0.5);

            e.mem.set_u8(this + 5, 1);
            e.mem.set_u8(this + 0x68, 1);
            e.set_global(DEBUG_TEXTURES_012005A0, 1u8);
            e.set_global(FLAG_012005A2, 1u8);
            let light = texture(e, 1, 1);
            e.mem.set_u32(ADAPTED_LIGHT_012005A4 + 4, light);
            args![this, 0x6000u32, 0x7000u32, 0x8000u32, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
