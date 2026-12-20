use super::configure::Configure;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{effect_passes, SHADER};

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const BS_SHADER_CONSTRUCT: u32 = 0x00be_2200;

const PASS_DELETE_00E80190: u32 = 0x00e8_0190;

const STAGE_DELETE_00E7ECD0: u32 = 0x00e7_ecd0;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const MEMSET: u32 = 0x00ec_61c0;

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

const ELEMENT_COUNT_012003EC: u32 = 0x0120_03ec;

const SHADER_MODEL_011F91C0: u32 = 0x011f_91c0;

const EFFECT_CONSTRUCT_00BA4080: u32 = 0x00ba_4080;

const ARRAY_SET_SIZE_00A90180: u32 = 0x00a9_0180;

const WORDS_011A9490: u32 = 0x011a_9490;

fn engine(e: &mut Engine) {
    for target in [
        EFFECT_CONSTRUCT_00BA4080,
        ARRAY_SET_SIZE_00A90180,
        VECTOR_CONSTRUCT,
    ] {
        e.register(target, |_, a| a[0].into_ret());
    }
    e.map(0x011a_9000, 0x1000);
    e.map(0x0120_0000, 0x1000);
}

const MAKE_PATH: u32 = 0x00be_0c00;

const FORMAT_00406D00: u32 = 0x0040_6d00;

const COMPILE_VERTEX_SHADER: u32 = 0x00be_0fe0;

const COMPILE_PIXEL_SHADER: u32 = 0x00be_1750;

fn b054_rig(e: &mut Engine, doubles: &[u32]) {
    for target in doubles {
        e.register(*target, |_, _| Ret::default());
    }
    let slots: Vec<u32> = (0..0x10).map(|slot| EFFECT_SLOT + 4 * slot).collect();
    e.put_vtable(EFFECT_VTABLE, &slots);
    for slot in [0x10u32, 0x14, 0x1c] {
        e.register(EFFECT_SLOT + slot, |_, _| Ret::default());
    }
    e.put_vtable(SUB_VTABLE, &[0, SUB_RENDER]);
    e.register(SUB_RENDER, |_, _| Ret::default());
    e.put_vtable(PARAM_VTABLE, &[PARAM_DELETE]);
    e.register(PARAM_DELETE, |_, _| Ret::default());
    e.put_vtable(TEXTURE_VTABLE, &[0; 0x27]);
    e.mem.set_u32(TEXTURE_VTABLE + 0x94, 0x0e47_0094);
    e.mem.set_u32(TEXTURE_VTABLE + 0x98, 0x0e47_0098);
    e.register(0x0e47_0094, |e, a| e.mem.u32(a[0] + 8).into_ret());
    e.register(0x0e47_0098, |e, a| e.mem.u32(a[0] + 0xc).into_ret());
    for page in [
        0x0109_9000u32,
        0x011a_9000,
        0x011a_d000,
        0x011a_e000,
        0x011f_9000,
    ] {
        e.map(page, 0x1000);
    }
    e.map(0x011f_f000, 0x1000);
    e.map(0x0120_0000, 0x1000);
}

fn loader_rig(e: &mut Engine) {
    rig(e);
    e.register(MEMSET, |e, a| {
        e.mem.write(a[0], &vec![a[1] as u8; a[2] as usize]);
        a[0].into_ret()
    });
    e.register(MAKE_PATH, |e, a| {
        e.mem.set_u32(a[1], a[0]);
        Ret::default()
    });
    e.register(FORMAT_00406D00, |e, a| {
        assert_eq!(a[1], 0x104);
        e.mem.set_u32(a[0], a[2]);
        Ret::default()
    });
    fn compile(e: &mut Engine, a: &[u32], pixel: bool) -> Ret {
        let shader = object(e, 0);
        let file = e.mem.u32(a[1]);
        e.mem.set_u32(shader + 8, file);
        let output = e.mem.u32(a[4]);
        e.mem.set_u32(shader + 0xc, output);
        e.mem.set_u32(shader + 0x10, a[3]);
        e.mem.set_u32(shader + 0x14, u32::from(pixel));
        for index in 0..8 {
            let word = e.mem.u32(a[2] + 4 * index);
            e.mem.set_u32(shader + 0x18 + 4 * index, word);
        }
        shader.into_ret()
    }
    e.register(COMPILE_VERTEX_SHADER, |e, a| compile(e, a, false));
    e.register(COMPILE_PIXEL_SHADER, |e, a| compile(e, a, true));
}

const WORDS_012003D4: u32 = 0x0120_03d4;

const ARRAY_SET_AT_00BA3AA0: u32 = 0x00ba_3aa0;

const TEXTURE_SET_00D47A40: u32 = 0x00d4_7a40;

const EFFECT_DESTRUCT_00BA3D30: u32 = 0x00ba_3d30;

const VECTOR_DESTRUCT: u32 = 0x00ec_5fce;

const GET_TEXTURE: u32 = 0x00ba_3780;

const BORROW_RENDERED_TEXTURE: u32 = 0x00ba_3840;

const RETURN_RENDERED_TEXTURE: u32 = 0x00ba_39a0;

const SET_PIXEL_CONSTANT: u32 = 0x00b8_a790;

const SHADER_PARAM_00B8A8B0: u32 = 0x00b8_a8b0;

const SHADER_PARAM_00B8A7C0: u32 = 0x00b8_a7c0;

const SHADER_PARAM_CONSTRUCT: u32 = 0x00b8_a9e0;

const INIT_CONSTANT_MAP: u32 = 0x00b8_ab10;

const TWO_TO_32_01099378: u32 = 0x0109_9378;

const EFFECT_LEVEL_012003C4: u32 = 0x0120_03c4;

const CONSTANT_012003C8: u32 = 0x0120_03c8;

const CONSTANT_011ADBD4: u32 = 0x011a_dbd4;

const ROWS_011ADE30: u32 = 0x011a_de30;

const BLUR_FLAG_012003CC: u32 = 0x0120_03cc;

const BLUR_FLAG_011F94A9: u32 = 0x011f_94a9;

const BLUR_STRENGTH_012003D0: u32 = 0x0120_03d0;

const CEIL: u32 = 0x00ec_9e10;

const FTOL: u32 = 0x00ec_62c0;

const RENDER_STATE_00B97FA0: u32 = 0x00b9_7fa0;

const RENDER_STATE_00B97FF0: u32 = 0x00b9_7ff0;

const PASS_COUNTER_011FF9F0: u32 = 0x011f_f9f0;

const RENDERER_011F9508: u32 = 0x011f_9508;

const EFFECT_STEP_00BA3B10: u32 = 0x00ba_3b10;

const EFFECT_STEP_00BA3B50: u32 = 0x00ba_3b50;

const EFFECT_STEP_00BA3C70: u32 = 0x00ba_3c70;

const POINTER_012003F4: u32 = 0x0120_03f4;

const PIXEL_PROFILE_00B4F380: u32 = 0x00b4_f380;

const EFFECT_VTABLE: u32 = 0x0e40_0000;

const EFFECT_SLOT: u32 = 0x0e41_0000;

const SUB_VTABLE: u32 = 0x0e42_0000;

const SUB_RENDER: u32 = 0x0e43_0004;

const PARAM_VTABLE: u32 = 0x0e44_0000;

const PARAM_DELETE: u32 = 0x0e45_0000;

const TEXTURE_VTABLE: u32 = 0x0e46_0000;

fn block(e: &mut Engine, words: &[u32]) -> u32 {
    let block = e.mem.alloc(4 * words.len().max(1) as u32);
    for (index, word) in words.iter().enumerate() {
        e.mem.set_u32(block + 4 * index as u32, *word);
    }
    block
}

fn sub_effect(e: &mut Engine) -> u32 {
    let sub = e.mem.alloc(0x40);
    e.mem.set_u32(sub, SUB_VTABLE);
    let first = block(e, &[0]);
    e.mem.set_u32(sub + 0x2c, first);
    e.mem.set_u16(sub + 0x32, 1);
    sub
}

fn effect(e: &mut Engine, count: u32) -> u32 {
    let this = e.mem.alloc(0x80);
    e.mem.set_u32(this, EFFECT_VTABLE);
    let subs: Vec<u32> = (0..count).map(|_| sub_effect(e)).collect();
    let subs = block(e, &subs);
    e.mem.set_u32(this + 0xc, subs);
    e.mem.set_u16(this + 0x12, count as u16);
    let params: Vec<u32> = (0..count).map(|index| 0x0e50_0000 + index).collect();
    let params = block(e, &params);
    e.mem.set_u32(this + 0x1c, params);
    let textures = block(e, &[0; 4]);
    e.mem.set_u32(this + 0x2c, textures);
    let pairs = block(e, &[0; 2]);
    let inputs: Vec<u32> = (0..count).map(|_| pairs).collect();
    let inputs = block(e, &inputs);
    e.mem.set_u32(this + 0x3c, inputs);
    let outputs = block(e, &vec![0; count as usize]);
    e.mem.set_u32(this + 0x4c, outputs);
    this
}

fn record_set_at(e: &mut Engine) -> u32 {
    let log = e.mem.alloc(0x400);
    e.register_double(ARRAY_SET_AT_00BA3AA0, move |e, a| {
        let used = e.mem.u32(log);
        let value = e.mem.u32(a[2]);
        for (index, word) in [a[0], a[1], value].iter().enumerate() {
            e.mem.set_u32(log + 4 + 12 * used + 4 * index as u32, *word);
        }
        e.mem.set_u32(log, used + 1);
        Ret::default()
    });
    log
}

fn effect_with_params(e: &mut Engine, count: u32, null: &[u32]) -> (u32, Vec<u32>) {
    let this = effect(e, count);
    let params: Vec<u32> = (0..count)
        .map(|index| {
            if null.contains(&index) {
                0
            } else {
                let param = e.mem.alloc(8);
                e.mem.set_u32(param, PARAM_VTABLE);
                param
            }
        })
        .collect();
    let block = block(e, &params);
    e.mem.set_u32(this + 0x1c, block);
    (this, params)
}

fn texture_holder(e: &mut Engine, width: u32, height: u32) -> u32 {
    let texture = e.mem.alloc(0x10);
    e.mem.set_u32(texture, TEXTURE_VTABLE);
    e.mem.set_u32(texture + 8, width);
    e.mem.set_u32(texture + 0xc, height);
    let holder = e.mem.alloc(8);
    e.mem.set_u32(holder + 4, texture);
    holder
}

fn texture_rig(e: &mut Engine, doubles: &[u32]) {
    b054_rig(e, doubles);
    e.register(GET_TEXTURE, |e, a| e.mem.u32(a[0] + 4).into_ret());
    e.register(SET_PIXEL_CONSTANT, |_, _| 0x7777_7777u32.into_ret());
    e.register(SHADER_PARAM_00B8A8B0, |_, _| 0x1234_5678u32.into_ret());
}

fn blur(e: &mut Engine, changed: bool, flags: u8, strength: f32) {
    for index in 0..3 {
        e.set_global(WORDS_011A9490 + 4 * index, 0.5f32);
        e.set_global(WORDS_012003D4 + 4 * index, 0.5f32);
    }
    if changed {
        e.set_global(WORDS_012003D4 + 8, f32::NAN);
    }
    e.set_global(BLUR_FLAG_012003CC, flags);
    e.set_global(BLUR_FLAG_011F94A9, flags);
    e.set_global(BLUR_STRENGTH_012003D0, strength);
}

fn render_rig(e: &mut Engine) {
    b054_rig(e, &[RENDER_STATE_00B97FA0, RENDER_STATE_00B97FF0]);
    e.register(CEIL, |_, a| {
        let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        value.ceil().into_ret()
    });
    e.register(FTOL, |_, a| {
        let value = f64::from_bits(u64::from(a[0]) | u64::from(a[1]) << 32);
        (value as i32).into_ret()
    });
}

fn setup_rig(e: &mut Engine) {
    b054_rig(
        e,
        &[
            ARRAY_SET_SIZE_00A90180,
            INIT_CONSTANT_MAP,
            SHADER_PARAM_00B8A8B0,
            SHADER_PARAM_00B8A7C0,
            EFFECT_STEP_00BA3B10,
            EFFECT_STEP_00BA3B50,
            EFFECT_STEP_00BA3C70,
        ],
    );
    e.register(MEMORY_ALLOCATE, |e, a| e.mem.alloc(a[1]).into_ret());
    e.register(SHADER_PARAM_CONSTRUCT, |_, a| a[0].into_ret());
}

fn manager(e: &mut Engine) -> u32 {
    let words: Vec<u32> = (0..0x60).map(|index| 0x0e80_0000 + 4 * index).collect();
    let table = block(e, &words);
    let manager = e.mem.alloc(0xc);
    e.mem.set_u32(manager + 8, table);
    manager
}

const MEMORY_FREE: u32 = 0x00aa_4060;

const FREE_00AA10F0: u32 = 0x00aa_10f0;

const BASE_00E814B0: u32 = 0x00e8_14b0;

const RENDERER_011F4748: u32 = 0x011f_4748;

const SCALE_011ADCC8: u32 = 0x011a_dcc8;

fn n070_rig(e: &mut Engine) {
    for target in [FREE_00AA10F0, MEMORY_FREE, EFFECT_DESTRUCT_00BA3D30] {
        e.register(target, |_, _| Ret::default());
    }
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::dispatch::DISPATCH)
        .family_with_doubles(&engine_typed::draw::DRAW)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::scene::SCENE)
}
#[test]
fn construct_shader() {
    Diff::new(entry!(0x00ba_53f0, effect_passes::construct_shader(Ptr, Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            let count = 0u32;
            let model = 2i32;
            rig(e);
            e.register(MEMSET, |_, a| a[0].into_ret());
            e.map(0x0120_0000, 0x1000);
            e.map(0x011f_9000, 0x1000);
            e.set_global::<u32>(ELEMENT_COUNT_012003EC, count);
            e.set_global::<i32>(SHADER_MODEL_011F91C0, model);
            let this = e.mem.alloc(0x130);
            e.mem.write(this, &[0xcc; 0x130]);
            e.mem.set_u32(this + 0x28, 0);
            let declaration = object(e, 0);
            args![this, declaration].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_53f0, effect_passes::construct_shader(Ptr, Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            let count = 0u32;
            let model = 3i32;
            rig(e);
            e.register(MEMSET, |_, a| a[0].into_ret());
            e.map(0x0120_0000, 0x1000);
            e.map(0x011f_9000, 0x1000);
            e.set_global::<u32>(ELEMENT_COUNT_012003EC, count);
            e.set_global::<i32>(SHADER_MODEL_011F91C0, model);
            let this = e.mem.alloc(0x130);
            e.mem.write(this, &[0xcc; 0x130]);
            e.mem.set_u32(this + 0x28, 0);
            let declaration = object(e, 0);
            args![this, declaration].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_53f0, effect_passes::construct_shader(Ptr, Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            let count = 7u32;
            let model = 2i32;
            rig(e);
            e.register(MEMSET, |_, a| a[0].into_ret());
            e.map(0x0120_0000, 0x1000);
            e.map(0x011f_9000, 0x1000);
            e.set_global::<u32>(ELEMENT_COUNT_012003EC, count);
            e.set_global::<i32>(SHADER_MODEL_011F91C0, model);
            let this = e.mem.alloc(0x130);
            e.mem.write(this, &[0xcc; 0x130]);
            e.mem.set_u32(this + 0x28, 0);
            let declaration = object(e, 0);
            args![this, declaration].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn construct_pair() {
    Diff::new(entry!(0x00ba_4640, effect_passes::construct_pair(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let this = e.mem.alloc(0x60);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn construct_composite() {
    Diff::new(entry!(0x00ba_4880, effect_passes::construct_composite(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            engine(e);
            for index in 0..3 {
                e.set_global(WORDS_011A9490 + 4 * index, 0x0e00_0000 + index);
            }
            let this = e.mem.alloc(0x88);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn construct() {
    Diff::new(entry!(0x00ba_4080, effect_passes::construct(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            let this = e.mem.alloc(0x58);
            e.mem.write(this, &[0xcc; 0x58]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn supply_inputs() {
    Diff::new(entry!(0x00ba_3e30, effect_passes::supply_inputs(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            b054_rig(e, &[TEXTURE_SET_00D47A40]);
            let this = effect(e, 2);
            let textures = e.mem.u32(this + 0x2c);
            e.mem.set_u32(textures, 0x0e60_0000);
            e.mem.set_u32(textures + 4, 0x0e60_0001);
            let sub = e.mem.u32(e.mem.u32(this + 0xc) + 4);
            e.mem.set_u16(sub + 0x30, 3);
            e.mem.set_u16(sub + 0x32, 0);
            let pairs = block(e, &[0, 5, 0xffff_ffff, 9]);
            let inputs = e.mem.u32(this + 0x3c);
            e.mem.set_u32(inputs + 4, pairs);
            let outputs = e.mem.u32(this + 0x4c);
            e.mem.set_u32(outputs + 4, 1);
            args![this, 1u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_3e30, effect_passes::supply_inputs(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            b054_rig(e, &[TEXTURE_SET_00D47A40]);
            let this = effect(e, 2);
            let textures = e.mem.u32(this + 0x2c);
            e.mem.set_u32(textures, 0x0e60_0000);
            e.mem.set_u32(textures + 4, 0x0e60_0001);
            let sub = e.mem.u32(e.mem.u32(this + 0xc) + 4);
            e.mem.set_u16(sub + 0x32, 0);
            let pairs = block(e, &[0, 5, 0xffff_ffff, 9]);
            let inputs = e.mem.u32(this + 0x3c);
            e.mem.set_u32(inputs + 4, pairs);
            let outputs = e.mem.u32(this + 0x4c);
            e.mem.set_u32(outputs + 4, 2);
            e.mem.set_u16(sub + 0x30, 0);
            args![this, 1u32].to_vec()
        })
        .run()
        .assert_same();
    for old in [0u32, 0x0e60_0001] {
        for new in [0u32, 0x0e60_0002] {
            Diff::new(entry!(0x00ba_3e30, effect_passes::supply_inputs(Ptr, u32)))
                .with(check)
                .setup(move |e, _| {
                    b054_rig(e, &[TEXTURE_SET_00D47A40]);
                    let this = effect(e, 1);
                    let sub = e.mem.u32(e.mem.u32(this + 0xc));
                    let slots = block(e, &[old, 0]);
                    e.mem.set_u32(sub + 0x2c, slots);
                    e.mem.set_u16(sub + 0x30, 2);
                    e.mem.set_u16(sub + 0x32, 2);
                    e.mem.set_u16(sub + 0x34, u16::from(old != 0));
                    let textures = e.mem.u32(this + 0x2c);
                    e.mem.set_u32(textures, new);
                    let pair = e.mem.u32(e.mem.u32(this + 0x3c));
                    e.mem.set_u32(pair, 1);
                    args![this, 0u32].to_vec()
                })
                .run()
                .assert_same();
        }
    }
}
#[test]
fn render() {
    Diff::new(entry!(
        0x00ba_3f20,
        effect_passes::render(Ptr, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        b054_rig(e, &[]);
        let this = effect(e, 2);
        args![this, 1u32, 2u32, 3u32, 4u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn render_active() {
    Diff::new(entry!(
        0x00ba_3fd0,
        effect_passes::render_active(Ptr, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        b054_rig(e, &[]);
        let this = effect(e, 3);
        let flags = e.mem.alloc(4);
        e.mem.write(flags, &[0, 1, 0]);
        e.mem.set_u32(this + 0x5c, flags);
        args![this, 1u32, 2u32, 3u32, 4u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn resize() {
    Diff::new(entry!(0x00ba_3f90, effect_passes::resize(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            b054_rig(e, &[ARRAY_SET_SIZE_00A90180]);
            let this = e.mem.alloc(0x58);
            args![this, 7u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn destroy_pair() {
    Diff::new(entry!(0x00ba_4190, effect_passes::destroy_pair(Ptr)))
        .with(check)
        .setup(|e, _| {
            b054_rig(e, &[EFFECT_DESTRUCT_00BA3D30]);
            let (this, _params) = effect_with_params(e, 2, &[1]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn destroy_composite() {
    Diff::new(entry!(0x00ba_4480, effect_passes::destroy_composite(Ptr)))
        .with(check)
        .setup(|e, _| {
            b054_rig(e, &[EFFECT_DESTRUCT_00BA3D30, VECTOR_DESTRUCT]);
            let (this, _params) = effect_with_params(e, 11, &[3]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn interpolate() {
    Diff::new(entry!(0x00ba_4270, effect_passes::interpolate(Ptr, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            texture_rig(e, &[]);
            let this = effect(e, 2);
            let textures = e.mem.u32(this + 0x2c);
            let wide = texture_holder(e, 4, 0);
            let tall = texture_holder(e, 0, 0x8000_0000);
            e.mem.set_u32(textures + 8, wide);
            e.mem.set_u32(textures + 4, tall);
            e.set_global(TWO_TO_32_01099378, 4_294_967_296.0f32);
            e.mem.set_u32(this + 0x58, 3);
            e.set_global(EFFECT_LEVEL_012003C4, 2.3f32);
            for row in 0..8u32 {
                for index in 0..15u32 {
                    let value = (row * 10 + index) as f32 / 7.0 - 4.8;
                    e.mem
                        .set_f32(ROWS_011ADE30 + row * 0xf0 + index * 0x10, value);
                }
            }
            e.mem.set_u8(this + 0x5c, 1);
            e.set_global(CONSTANT_012003C8, 7.0f32);
            e.set_global(CONSTANT_011ADBD4, 8.0f32);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_4270, effect_passes::interpolate(Ptr, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            texture_rig(e, &[]);
            let this = effect(e, 2);
            let textures = e.mem.u32(this + 0x2c);
            let wide = texture_holder(e, 4, 0);
            let tall = texture_holder(e, 0, 0x8000_0000);
            e.mem.set_u32(textures + 8, wide);
            e.mem.set_u32(textures + 4, tall);
            e.set_global(TWO_TO_32_01099378, 4_294_967_296.0f32);
            e.mem.set_u32(this + 0x58, 3);
            for row in 0..8u32 {
                for index in 0..15u32 {
                    let value = (row * 10 + index) as f32;
                    e.mem
                        .set_f32(ROWS_011ADE30 + row * 0xf0 + index * 0x10, value);
                }
            }
            e.set_global(CONSTANT_012003C8, 7.0f32);
            e.set_global(CONSTANT_011ADBD4, 8.0f32);
            e.mem.set_u8(this + 0x5c, 0);
            e.set_global(EFFECT_LEVEL_012003C4, 2.0f32);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn borrow_textures() {
    Diff::new(entry!(
        0x00ba_4530,
        effect_passes::borrow_textures(Ptr, u32)
    ))
    .with(check)
    .setup(|e, _| {
        b054_rig(e, &[BORROW_RENDERED_TEXTURE]);
        record_set_at(e);
        let this = e.mem.alloc(0x80);
        args![this, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn return_textures() {
    Diff::new(entry!(0x00ba_4580, effect_passes::return_textures(Ptr)))
        .with(check)
        .setup(|e, _| {
            b054_rig(e, &[RETURN_RENDERED_TEXTURE]);
            let this = effect(e, 1);
            let textures = e.mem.u32(this + 0x2c);
            e.mem.set_u32(textures + 8, 0x0e70_0002);
            e.mem.set_u32(textures + 0xc, 0x0e70_0003);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn active() {
    for (offset, value, first, second, strength) in [
        (0, 0.5f32, 1u8, 1u8, 0.0f32),
        (0, 0.25, 1, 1, 0.0),
        (4, 0.25, 0, 1, 0.0),
        (8, 0.25, 1, 0, -0.5),
        (0, f32::NAN, 1, 1, 0.0),
        (4, f32::NAN, 1, 1, 0.0),
        (8, f32::NAN, 1, 1, 0.0),
        (0, 0.5, 0, 0, 0.25),
        (0, 0.5, 0, 0, f32::NAN),
    ] {
        Diff::new(entry!(0x00ba_45d0, effect_passes::active(Ptr) -> u32))
            .with(check)
            .setup(move |e, _| {
                b054_rig(e, &[]);
                blur(e, false, first, strength);
                e.set_global(WORDS_012003D4 + offset, value);
                e.set_global(BLUR_FLAG_011F94A9, second);
                args![0u32].to_vec()
            })
            .run()
            .assert_same();
    }
}
#[test]
fn render_blur() {
    Diff::new(entry!(
        0x00ba_4d20,
        effect_passes::render_blur(Ptr, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        render_rig(e);
        let this = effect(e, 11);
        blur(e, false, 0, 0.5);
        e.set_global(PASS_COUNTER_011FF9F0, 5u32);
        args![this, 1u32, 2u32, 3u32, 4u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ba_4d20,
        effect_passes::render_blur(Ptr, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        render_rig(e);
        let this = effect(e, 11);
        blur(e, true, 1, 2.5);
        args![this, 1u32, 2u32, 3u32, 4u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ba_4d20,
        effect_passes::render_blur(Ptr, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        render_rig(e);
        let this = effect(e, 11);
        blur(e, true, 1, 1.0);
        args![this, 1u32, 2u32, 3u32, 4u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn inverse_size() {
    Diff::new(entry!(0x00ba_4ee0, effect_passes::inverse_size(Ptr, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            texture_rig(e, &[]);
            let this = effect(e, 10);
            let textures = e.mem.u32(this + 0x2c);
            let holder = texture_holder(e, 4, 8);
            e.mem.set_u32(textures, holder);
            e.set_global(BLUR_STRENGTH_012003D0, 0.75f32);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_4ee0, effect_passes::inverse_size(Ptr, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            texture_rig(e, &[]);
            let this = effect(e, 10);
            let textures = e.mem.u32(this + 0x2c);
            e.set_global(BLUR_STRENGTH_012003D0, 0.75f32);
            e.mem.set_u32(textures, 0);
            let renderer = e.mem.alloc(4);
            e.put_vtable(0x0e48_0000, &[0; 0x33]);
            e.mem.set_u32(0x0e48_0000 + 0xc8, 0x0e49_00c8);
            e.mem.set_u32(renderer, 0x0e48_0000);
            e.set_global(RENDERER_011F9508, renderer);
            let object = e.mem.alloc(4);
            e.register_double(0x0e49_00c8, move |_, _| object.into_ret());
            e.put_vtable(0x0e4a_0000, &[0; 0x25]);
            e.mem.set_u32(0x0e4a_0000 + 0x8c, 0x0e4b_008c);
            e.mem.set_u32(0x0e4a_0000 + 0x90, 0x0e4b_0090);
            e.mem.set_u32(object, 0x0e4a_0000);
            e.register(0x0e4b_008c, |_, _| 2u32.into_ret());
            e.register(0x0e4b_0090, |_, _| 16u32.into_ret());
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn setup_pair() {
    Diff::new(entry!(
        0x00ba_46c0,
        effect_passes::setup_pair(Ptr, Ptr, u32)
    ))
    .with(check)
    .setup(|e, _| {
        setup_rig(e);
        record_set_at(e);
        let manager = manager(e);
        let this = e.mem.alloc(0x60);
        e.mem.set_u32(this + 0x58, 3);
        e.mem.set_u8(this + 0x5c, 1);
        args![this, manager, 0u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00ba_46c0,
        effect_passes::setup_pair(Ptr, Ptr, u32)
    ))
    .with(check)
    .setup(|e, _| {
        setup_rig(e);
        record_set_at(e);
        let manager = self::manager(e);
        let this = e.mem.alloc(0x60);
        e.mem.set_u32(this + 0x58, 3);
        args![this, manager, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn setup_composite() {
    Diff::new(entry!(
        0x00ba_4940,
        effect_passes::setup_composite(Ptr, Ptr, u32)
    ))
    .with(check)
    .setup(|e, _| {
        setup_rig(e);
        record_set_at(e);
        let manager = manager(e);
        let this = e.mem.alloc(0x80);
        args![this, manager, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn release_global() {
    Diff::new(entry!(0x00ba_50d0, effect_passes::release_global()))
        .with(check)
        .setup(|e, _| {
            b054_rig(e, &[IMPORT_INTERLOCKED_DECREMENT]);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_50d0, effect_passes::release_global()))
        .with(check)
        .setup(|e, _| {
            b054_rig(e, &[IMPORT_INTERLOCKED_DECREMENT]);
            let object = e.mem.alloc(8);
            e.mem.set_u32(object, SUB_VTABLE);
            e.set_global(POINTER_012003F4, object);
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn element_count() {
    Diff::new(entry!(0x00ba_52d0, effect_passes::element_count() -> u32))
        .with(check)
        .setup(|e, _| {
            b054_rig(e, &[]);
            e.set_global(SHADER_MODEL_011F91C0, 1i32);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_52d0, effect_passes::element_count() -> u32))
        .with(check)
        .setup(|e, _| {
            b054_rig(e, &[]);
            e.set_global(SHADER_MODEL_011F91C0, 3i32);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_52d0, effect_passes::element_count() -> u32))
        .with(check)
        .setup(|e, _| {
            b054_rig(e, &[]);
            e.set_global(SHADER_MODEL_011F91C0, 3i32);
            e.set_global(ELEMENT_COUNT_012003EC, 0u32);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_52d0, effect_passes::element_count() -> u32))
        .with(check)
        .setup(|e, _| {
            b054_rig(e, &[]);
            e.set_global(ELEMENT_COUNT_012003EC, 0u32);
            e.set_global(SHADER_MODEL_011F91C0, 1i32);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_52d0, effect_passes::element_count() -> u32))
        .with(check)
        .setup(|e, _| {
            b054_rig(e, &[]);
            e.set_global(ELEMENT_COUNT_012003EC, 0u32);
            e.set_global(SHADER_MODEL_011F91C0, 2i32);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_52d0, effect_passes::element_count() -> u32))
        .with(check)
        .setup(|e, _| {
            b054_rig(e, &[]);
            e.set_global(SHADER_MODEL_011F91C0, 2i32);
            e.set_global(ELEMENT_COUNT_012003EC, 0x77u32);
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn compile() {
    Diff::new(entry!(0x00ba_5130, effect_passes::compile(Ptr)))
        .with(check)
        .setup(|e, _| {
            loader_rig(e);
            e.register(PIXEL_PROFILE_00B4F380, |_, _| 0x0e90_0000u32.into_ret());
            let this = e.mem.alloc(0x84);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn assign_pass() {
    Diff::new(entry!(0x00ba_53c0, effect_passes::assign_pass(Ptr, Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            b054_rig(e, &[PASS_DELETE_00E80190]);
            let old = e.mem.alloc(0x68);
            e.mem.set_u32(old + 0x64, 1);
            let new = e.mem.alloc(0x68);
            e.mem.set_u32(new + 0x64, 1);
            let slot = block(e, &[old]);
            let source = block(e, &[new]);
            args![slot, source].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn delete_buffer() {
    Diff::new(entry!(0x00ba_4050, effect_passes::delete_buffer(Ptr, u32) -> Ptr))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            let array = e.mem.alloc(0x10);
            e.mem.set_u32(array + 4, 0x4444);
            args![array, 0x100u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_4050, effect_passes::delete_buffer(Ptr, u32) -> Ptr))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            let array = e.mem.alloc(0x10);
            e.mem.set_u32(array + 4, 0x4444);
            args![array, 1u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn delete() {
    Diff::new(entry!(0x00ba_4170, effect_passes::delete(Ptr, u32) -> Ptr))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            let effect = e.mem.alloc(0x40);
            args![effect, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_4170, effect_passes::delete(Ptr, u32) -> Ptr))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            let effect = e.mem.alloc(0x40);
            args![effect, 3u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn map_index() {
    Diff::new(entry!(0x00ba_5060, effect_passes::map_index(u32) -> u32))
        .with(check)
        .inputs(&[engine_core::typed::diff::Input::Of(&[
            1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11,
        ])])
        .setup(|e, c| {
            n070_rig(e);
            c.words()
        })
        .run()
        .assert_same();
}
#[test]
fn restore() {
    Diff::new(entry!(0x00ba_5100, effect_passes::restore(Ptr) -> Ret))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            e.register(0x0e90_0000, |_, _| Ret::default());
            e.register(0x0e90_0004, |_, _| Ret::default());
            e.register(BASE_00E814B0, |_, _| Ret {
                eax: 9,
                ..Ret::default()
            });
            let first_vtable = e.mem.alloc(0xa4);
            e.mem.set_u32(first_vtable + 0xa0, 0x0e90_0000);
            let first = e.mem.alloc(4);
            e.mem.set_u32(first, first_vtable);
            let second_vtable = e.mem.alloc(0x8c);
            e.mem.set_u32(second_vtable + 0x88, 0x0e90_0004);
            let second = e.mem.alloc(4);
            e.mem.set_u32(second, second_vtable);
            let this = e.mem.alloc(0x84);
            e.mem.set_u32(this + 0x7c, first);
            e.mem.set_u32(this + 0x80, second);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_5100, effect_passes::restore(Ptr) -> Ret))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            e.register(0x0e90_0000, |_, _| Ret::default());
            e.register(0x0e90_0004, |_, _| Ret::default());
            e.register(BASE_00E814B0, |_, _| Ret {
                eax: 9,
                ..Ret::default()
            });
            let first_vtable = e.mem.alloc(0xa4);
            e.mem.set_u32(first_vtable + 0xa0, 0x0e90_0000);
            let first = e.mem.alloc(4);
            e.mem.set_u32(first, first_vtable);
            let second_vtable = e.mem.alloc(0x8c);
            e.mem.set_u32(second_vtable + 0x88, 0x0e90_0004);
            let second = e.mem.alloc(4);
            e.mem.set_u32(second, second_vtable);
            let this = e.mem.alloc(0x84);
            e.mem.set_u32(this + 0x7c, first);
            e.mem.set_u32(this + 0x80, second);
            e.mem.set_u32(this + 0x28, 1);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn select_pass() {
    Diff::new(entry!(0x00ba_52b0, effect_passes::select_pass(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            e.map(0x0126_f000, 0x1000);
            e.register(0x0e90_0008, |_, _| Ret::default());
            let vtable = e.mem.alloc(0x130);
            e.mem.set_u32(vtable + 0x128, 0x0e90_0008);
            let this = e.mem.alloc(0x80);
            e.mem.set_u32(this, vtable);
            e.mem.set_u32(this + 0x74, 0x74);
            e.mem.set_u32(this + 0x78, 0x78);
            args![this, 0x41u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_52b0, effect_passes::select_pass(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            e.map(0x0126_f000, 0x1000);
            e.register(0x0e90_0008, |_, _| Ret::default());
            let vtable = e.mem.alloc(0x130);
            e.mem.set_u32(vtable + 0x128, 0x0e90_0008);
            let this = e.mem.alloc(0x80);
            e.mem.set_u32(this, vtable);
            e.mem.set_u32(this + 0x74, 0x74);
            e.mem.set_u32(this + 0x78, 0x78);
            args![this, 0x40u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn init_constants() {
    Diff::new(entry!(0x00ba_52f0, effect_passes::init_constants(Ptr)))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            e.map(0x0126_f000, 0x1000);
            e.register(0x0e90_0008, |_, _| Ret::default());
            let vtable = e.mem.alloc(0x130);
            e.mem.set_u32(vtable + 0x128, 0x0e90_0008);
            let this = e.mem.alloc(0x80);
            e.mem.set_u32(this, vtable);
            e.mem.set_u32(this + 0x74, 0x74);
            e.mem.set_u32(this + 0x78, 0x78);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn set_aspect() {
    Diff::new(entry!(0x00ba_5320, effect_passes::set_aspect()))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            e.map(0x011f_4000, 0x1000);
            e.map(0x011a_d000, 0x1000);
            e.map(0x0109_9000, 0x1000);
            e.set_global(TWO_TO_32_01099378, 4_294_967_296.0f32);
            e.set_global(SCALE_011ADCC8, 3.0f32);
            e.register(0x0e90_0010, |e, _| e.mem.u32(0x011f_4f00).into_ret());
            e.register(0x0e90_0014, |_, _| 16_777_217u32.into_ret());
            e.register(0x0e90_0018, |_, _| 813u32.into_ret());
            let renderer_vtable = e.mem.alloc(0xcc);
            e.mem.set_u32(renderer_vtable + 0xc8, 0x0e90_0010);
            let renderer = e.mem.alloc(4);
            e.mem.set_u32(renderer, renderer_vtable);
            e.set_global(RENDERER_011F4748, renderer);
            let group_vtable = e.mem.alloc(0x94);
            e.mem.set_u32(group_vtable + 0x8c, 0x0e90_0014);
            e.mem.set_u32(group_vtable + 0x90, 0x0e90_0018);
            let group = e.mem.alloc(4);
            e.mem.set_u32(group, group_vtable);
            e.set_global(0x011f_4f00, group);
            vec![]
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00ba_5320, effect_passes::set_aspect()))
        .with(check)
        .setup(|e, _| {
            n070_rig(e);
            e.map(0x011f_4000, 0x1000);
            e.map(0x011a_d000, 0x1000);
            e.map(0x0109_9000, 0x1000);
            e.set_global(TWO_TO_32_01099378, 4_294_967_296.0f32);
            e.set_global(SCALE_011ADCC8, 2.0f32);
            e.register(0x0e90_0010, |e, _| e.mem.u32(0x011f_4f00).into_ret());
            let renderer_vtable = e.mem.alloc(0xcc);
            e.mem.set_u32(renderer_vtable + 0xc8, 0x0e90_0010);
            let renderer = e.mem.alloc(4);
            e.mem.set_u32(renderer, renderer_vtable);
            e.set_global(RENDERER_011F4748, renderer);
            let group_vtable = e.mem.alloc(0x94);
            e.mem.set_u32(group_vtable + 0x8c, 0x0e90_0014);
            e.mem.set_u32(group_vtable + 0x90, 0x0e90_0018);
            let group = e.mem.alloc(4);
            e.mem.set_u32(group, group_vtable);
            e.set_global(0x011f_4f00, group);
            e.register(0x0e90_0014, |_, _| 0x8000_0000u32.into_ret());
            e.register(0x0e90_0018, |_, _| 0x4000_0000u32.into_ret());
            vec![]
        })
        .run()
        .assert_same();
}
