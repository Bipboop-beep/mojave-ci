use super::post_process::vobject;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::Diff;
use engine_typed::shader::{bolt_effect, SHADER};

const EFFECT_CONSTRUCT_00BA4080: u32 = 0x00ba_4080;

const ARRAY_SET_SIZE_00A90180: u32 = 0x00a9_0180;

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const BS_SHADER_CONSTRUCT: u32 = 0x00be_2200;

const PASS_DELETE_00E80190: u32 = 0x00e8_0190;

const STAGE_DELETE_00E7ECD0: u32 = 0x00e7_ecd0;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const MEMSET: u32 = 0x00ec_61c0;

const MAKE_PATH: u32 = 0x00be_0c00;

const FORMAT_00406D00: u32 = 0x0040_6d00;

const COMPILE_VERTEX_SHADER: u32 = 0x00be_0fe0;

const COMPILE_PIXEL_SHADER: u32 = 0x00be_1750;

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

const FLOATS_01201F30: u32 = 0x0120_1f30;

const TEXTURE_01201F40: u32 = 0x0120_1f40;

const TEXTURE_01201F48: u32 = 0x0120_1f48;

const POINTER_01201F58: u32 = 0x0120_1f58;

const ARRAY_SET_00BA3AA0: u32 = 0x00ba_3aa0;

const TEXTURE_DESTRUCT_00BA3A00: u32 = 0x00ba_3a00;

const EFFECT_DESTRUCT_00BA3D30: u32 = 0x00ba_3d30;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const EFFECT_SET_UP_00BA3F90: u32 = 0x00ba_3f90;

const GET_TEXTURE: u32 = 0x00b5_5840;

const TEXTURE_SET_00BA37F0: u32 = 0x00ba_37f0;

const TEXTURE_CALL_00BA3760: u32 = 0x00ba_3760;

const SHADER_PARAM_CONSTRUCT: u32 = 0x00b8_a9e0;

const SHADER_PARAM_INIT_CONSTANT_MAP: u32 = 0x00b8_ab10;

const SHADER_PARAM_SET_PIXEL_CONSTANT: u32 = 0x00b8_a790;

const EFFECT_CALL_00BA3C00: u32 = 0x00ba_3c00;

const EFFECT_CALL_00BA3C70: u32 = 0x00ba_3c70;

const CONSTANT_011AE614: u32 = 0x011a_e614;

const CONSTANT_01201F2C: u32 = 0x0120_1f2c;

const CONSTANT_011AE618: u32 = 0x011a_e618;

const PIXEL_PROFILE_00B4F380: u32 = 0x00b4_f380;

fn effect(e: &mut Engine) -> u32 {
    let this = e.mem.alloc(0x58);
    let first = e.mem.alloc(0x14);
    let second = e.mem.alloc(0x14);
    e.mem.set_u32(this + 0x1c, first);
    e.mem.set_u32(this + 0x2c, second);
    this
}

fn engine(e: &mut Engine) {
    rig(e);
    e.map(0x0120_1000, 0x1000);
    e.map(0x011a_e000, 0x1000);
    e.register(ARRAY_SET_00BA3AA0, |e, a| {
        let word = e.mem.u32(a[2]);
        let elements = e.mem.u32(a[0] + 4);
        e.mem.set_u32(elements + 4 * a[1], word);
        Ret::default()
    });
    for target in [
        TEXTURE_DESTRUCT_00BA3A00,
        EFFECT_DESTRUCT_00BA3D30,
        MEMORY_DEALLOCATE,
        EFFECT_SET_UP_00BA3F90,
        ARRAY_SET_SIZE_00A90180,
        GET_TEXTURE,
        TEXTURE_SET_00BA37F0,
        TEXTURE_CALL_00BA3760,
        SHADER_PARAM_INIT_CONSTANT_MAP,
        SHADER_PARAM_SET_PIXEL_CONSTANT,
        EFFECT_CALL_00BA3C00,
        EFFECT_CALL_00BA3C70,
    ] {
        e.register(target, |_, _| Ret::default());
    }
    e.register(SHADER_PARAM_CONSTRUCT, |_, a| a[0].into_ret());
}

const TEXTURE_01201F44: u32 = 0x0120_1f44;

const RENDERER_CALL_00E814B0: u32 = 0x00e8_14b0;

const SEGMENT_COUNT_01201F50: u32 = 0x0120_1f50;

const SHADER_MODEL_011F91C0: u32 = 0x011f_91c0;

fn n071_effect(e: &mut Engine) -> u32 {
    let this = e.mem.alloc(0x200);
    let array = e.mem.alloc(0x14);
    for index in [0u32, 1, 3] {
        e.mem.set_u32(array + 4 * index, 0x7000 + index);
    }
    e.mem.set_u32(this + 0x2c, array);
    this
}
fn check(entry: (u32, AbiFn)) -> Diff {
    Diff::new(entry)
        .control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
        .family_with_doubles(&engine_typed::scene::SCENE)
}
#[test]
fn construct() {
    check(entry!(0x00bc_0600, bolt_effect::construct(Ptr) -> Ptr))
        .setup(|e, _| {
            e.register(EFFECT_CONSTRUCT_00BA4080, |_, a| a[0].into_ret());
            e.register(ARRAY_SET_SIZE_00A90180, |_, a| a[0].into_ret());
            e.map(0x0120_1000, 0x1000);
            let this = e.mem.alloc(0x58);
            e.mem.write(this, &[0xcc; 8]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn setup() {
    check(entry!(0x00bc_06c0, bolt_effect::setup(Ptr, Ptr, u32)))
        .setup(|e, _| {
            engine(e);
            e.set_global::<u32>(TEXTURE_01201F40, 0x0e60_0000);
            e.set_global::<u32>(TEXTURE_01201F48, 0x0e61_0000);
            e.set_global::<f32>(CONSTANT_011AE614, 2.0);
            e.set_global::<f32>(CONSTANT_01201F2C, 3.0);
            e.set_global::<f32>(CONSTANT_011AE618, 4.0);
            e.set_global::<u32>(FLOATS_01201F30, 0x7f80_0001);
            let this = effect(e);
            let owner = e.mem.alloc(0xc);
            let holder = e.mem.alloc(0x130);
            e.mem.set_u32(owner + 8, holder);
            e.mem.set_u32(holder + 0x12c, 0x0e70_0100);
            args![this, owner, 0xdead_beefu32].to_vec()
        })
        .run()
        .assert_same();
    check(entry!(0x00bc_06c0, bolt_effect::setup(Ptr, Ptr, u32)))
        .setup(|e, _| {
            engine(e);
            e.register(MEMORY_ALLOCATE, |e, a| {
                if a[1] == 0x88 {
                    Ret::default()
                } else {
                    e.mem.alloc(a[1]).into_ret()
                }
            });
            e.map(0, 0x1000);
            let this = effect(e);
            let owner = e.mem.alloc(0xc);
            let holder = e.mem.alloc(0x130);
            e.mem.set_u32(owner + 8, holder);
            args![this, owner, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn clear_global() {
    check(entry!(0x00bc_0940, bolt_effect::clear_global()))
        .setup(|e, _| {
            engine(e);
            let shared = object(e, 2);
            e.set_global::<u32>(POINTER_01201F58, shared);
            vec![]
        })
        .run()
        .assert_same();
}
#[test]
fn compile() {
    check(entry!(0x00bc_09b0, bolt_effect::compile(Ptr)))
        .setup(|e, _| {
            loader_rig(e);
            e.register(PIXEL_PROFILE_00B4F380, |_, _| 0x0e77_0000u32.into_ret());
            let this = e.mem.alloc(0x194);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn release_textures() {
    check(entry!(0x00bc_0500, bolt_effect::release_textures(Ptr)))
        .setup(|e, _| {
            rig(e);
            e.map(0x0120_1000, 0x1000);
            e.register(TEXTURE_SET_00BA37F0, |_, _| Ret::default());
            let shared = object(e, 1);
            e.set_global(TEXTURE_01201F44, shared);
            let this = n071_effect(e);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn supply() {
    check(entry!(0x00bc_0550, bolt_effect::supply(Ptr, u32) -> bool))
        .setup(|e, _| {
            rig(e);
            e.map(0x0120_1000, 0x1000);
            e.map(0x011a_e000, 0x1000);
            e.register(TEXTURE_SET_00BA37F0, |_, _| Ret::default());
            e.register(SHADER_PARAM_SET_PIXEL_CONSTANT, |_, _| Ret::default());
            e.set_global(TEXTURE_01201F40, 0x40u32);
            e.set_global(TEXTURE_01201F44, 0x44u32);
            e.set_global(TEXTURE_01201F48, 0x48u32);
            e.set_global(CONSTANT_011AE614, 0x7f80_0001u32);
            e.set_global(FLOATS_01201F30 + 0xc, 3.0f32);
            let this = n071_effect(e);
            let parameters = e.mem.alloc(8);
            e.mem.set_u32(parameters, 0x88);
            e.mem.set_u32(this + 0x1c, parameters);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn reset() {
    check(entry!(0x00bc_0970, bolt_effect::reset(Ptr)))
        .setup(|e, _| {
            rig(e);
            e.register(RENDERER_CALL_00E814B0, |_, _| Ret::default());
            let this = vobject(e, 0x200, &[]);
            e.call(0x00bc_0920, &args![this]);
            let first = vobject(e, 8, &[]);
            let second = vobject(e, 8, &[]);
            e.mem.set_u32(this + 0x18c, first);
            e.mem.set_u32(this + 0x190, second);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    check(entry!(0x00bc_0970, bolt_effect::reset(Ptr)))
        .setup(|e, _| {
            rig(e);
            e.register(RENDERER_CALL_00E814B0, |_, _| Ret::default());
            let this = vobject(e, 0x200, &[]);
            e.call(0x00bc_0920, &args![this]);
            let first = vobject(e, 8, &[]);
            let second = vobject(e, 8, &[]);
            e.mem.set_u32(this + 0x18c, first);
            e.mem.set_u32(this + 0x190, second);
            e.mem.set_u32(this + 0x28, 1);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn segment_count() {
    check(entry!(0x00bc_0b40, bolt_effect::segment_count() -> u32))
        .setup(|e, _| {
            rig(e);
            e.map(0x0120_1000, 0x1000);
            e.map(0x011f_9000, 0x1000);
            e.set_global(SHADER_MODEL_011F91C0, 1i32);
            vec![]
        })
        .run()
        .assert_same();
    check(entry!(0x00bc_0b40, bolt_effect::segment_count() -> u32))
        .setup(|e, _| {
            rig(e);
            e.map(0x0120_1000, 0x1000);
            e.map(0x011f_9000, 0x1000);
            e.set_global(SHADER_MODEL_011F91C0, 3i32);
            vec![]
        })
        .run()
        .assert_same();
    check(entry!(0x00bc_0b40, bolt_effect::segment_count() -> u32))
        .setup(|e, _| {
            rig(e);
            e.map(0x0120_1000, 0x1000);
            e.map(0x011f_9000, 0x1000);
            e.set_global(SHADER_MODEL_011F91C0, 3i32);
            e.set_global(SEGMENT_COUNT_01201F50, 0u32);
            vec![]
        })
        .run()
        .assert_same();
}

#[test]
fn destroy() {
    check(entry!(0x00bc_0360, bolt_effect::destroy(Ptr)))
        .inputs(&[engine_core::typed::diff::Input::Flag])
        .setup(|e, c| {
            engine(e);
            let this = effect(e);
            if c.word(0) != 0 {
                let param = vobject(e, 8, &[]);
                e.mem.set_u32(e.mem.u32(this + 0x1c), param);
                for i in [2, 3, 4] {
                    let texture = e.mem.alloc(16);
                    e.mem.set_u32(e.mem.u32(this + 0x2c) + 4 * i, texture);
                }
                for at in [TEXTURE_01201F40, TEXTURE_01201F44, TEXTURE_01201F48] {
                    let held = object(e, 1);
                    e.mem.set_u32(at, held);
                }
            }
            vec![this]
        })
        .run()
        .assert_same();
}
