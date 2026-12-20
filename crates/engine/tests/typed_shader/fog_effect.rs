const VIEWER_STRING: u32 = 0x00a7_d330;

const VIEWER_STRING_FLOAT: u32 = 0x00a7_d550;

const STRINGS_SET_SIZE: u32 = 0x0096_ad30;

const STRINGS_SET_AT: u32 = 0x0096_ae90;

const ARRAY_SET_00BA3AA0: u32 = 0x00ba_3aa0;

const TEXTURE_DESTRUCT_00BA3A00: u32 = 0x00ba_3a00;

const EFFECT_DESTRUCT_00BA3D30: u32 = 0x00ba_3d30;
use super::configure::Configure;
use super::post_process::vobject;
use engine as _;
use engine_core::prelude::*;
use engine_core::typed::diff::{Diff, Input};
use engine_typed::shader::{fog_effect, SHADER};

const EFFECT_CONSTRUCT_00BA4080: u32 = 0x00ba_4080;

const ARRAY_SET_SIZE_00A90180: u32 = 0x00a9_0180;

const WORDS_011A9BE0: u32 = 0x011a_9be0;

fn engine(e: &mut Engine) {
    e.register(EFFECT_CONSTRUCT_00BA4080, |_, a| a[0].into_ret());
    e.register(ARRAY_SET_SIZE_00A90180, |_, a| a[0].into_ret());
    e.map(0x011a_9000, 0x1000);
    e.map(0x0120_0000, 0x1000);
}

const IMPORT_INTERLOCKED_INCREMENT: u32 = 0x00fd_f1c0;

const IMPORT_INTERLOCKED_DECREMENT: u32 = 0x00fd_f1c4;

const VECTOR_CONSTRUCT: u32 = 0x00ec_782f;

const BS_SHADER_CONSTRUCT: u32 = 0x00be_2200;

const PASS_DELETE_00E80190: u32 = 0x00e8_0190;

const STAGE_DELETE_00E7ECD0: u32 = 0x00e7_ecd0;

const MEMORY_ALLOCATE: u32 = 0x00aa_3e40;

const NEW_PASS_00E804D0: u32 = 0x00e8_04d0;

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

const BASE_DESTRUCT_00A5C240: u32 = 0x00a5_c240;

const NI_FREE_SIZED_00AA1460: u32 = 0x00aa_1460;

const MEMORY_DEALLOCATE: u32 = 0x00aa_4060;

const TEXTURE_01200810: u32 = 0x0120_0810;

const TEXTURE_01200814: u32 = 0x0120_0814;

const TEXTURE_01200818: u32 = 0x0120_0818;

const TEXTURE_0120083C: u32 = 0x0120_083c;

const TEXTURE_01200840: u32 = 0x0120_0840;

const EFFECT_SET_UP_00BA3F90: u32 = 0x00ba_3f90;

const GET_TEXTURE: u32 = 0x00b5_5840;

const TEXTURE_SET_00BA37F0: u32 = 0x00ba_37f0;

const TEXTURE_CALL_00BA3760: u32 = 0x00ba_3760;

const IMAGE_SPACE_TEXTURE_GET_TEXTURE: u32 = 0x00ba_3780;

const SHADER_PARAM_CONSTRUCT: u32 = 0x00b8_a9e0;

const SHADER_PARAM_INIT_CONSTANT_MAP: u32 = 0x00b8_ab10;

const SHADER_PARAM_SET_PIXEL_CONSTANT: u32 = 0x00b8_a790;

const EFFECT_CALL_00BA3BA0: u32 = 0x00ba_3ba0;

const EFFECT_CALL_00BA3C00: u32 = 0x00ba_3c00;

const EFFECT_CALL_00BA3C70: u32 = 0x00ba_3c70;

const TWO_TO_32_01099378: u32 = 0x0109_9378;

const CONSTANT_011AE5EC: u32 = 0x011a_e5ec;

const FLAG_012007F8: u32 = 0x0120_07f8;

const SCALE_011AE5E8: u32 = 0x011a_e5e8;

const CONSTANT_011AE600: u32 = 0x011a_e600;

const CONSTANT_01200834: u32 = 0x0120_0834;

const CALL_00C072C0: u32 = 0x00c0_72c0;

const STAGE_CALL_00E7DE90: u32 = 0x00e7_de90;

fn b056_engine(e: &mut Engine) {
    rig(e);
    for page in [0x0120_0000u32, 0x0120_1000, 0x011a_e000, 0x0109_9000] {
        e.map(page, 0x1000);
    }
    e.register(ARRAY_SET_00BA3AA0, |e, a| {
        let word = e.mem.u32(a[2]);
        let elements = e.mem.u32(a[0] + 4);
        e.mem.set_u32(elements + 4 * a[1], word);
        Ret::default()
    });
    for target in [
        BASE_DESTRUCT_00A5C240,
        NI_FREE_SIZED_00AA1460,
        MEMORY_DEALLOCATE,
        TEXTURE_DESTRUCT_00BA3A00,
        EFFECT_DESTRUCT_00BA3D30,
        EFFECT_SET_UP_00BA3F90,
        ARRAY_SET_SIZE_00A90180,
        GET_TEXTURE,
        TEXTURE_SET_00BA37F0,
        TEXTURE_CALL_00BA3760,
        SHADER_PARAM_INIT_CONSTANT_MAP,
        SHADER_PARAM_SET_PIXEL_CONSTANT,
        EFFECT_CALL_00BA3BA0,
        EFFECT_CALL_00BA3C00,
        EFFECT_CALL_00BA3C70,
        CALL_00C072C0,
        STAGE_CALL_00E7DE90,
        NEW_PASS_00E804D0,
        0x0e9f_0094,
        0x0e9f_0098,
    ] {
        e.register(target, |_, _| Ret::default());
    }
    e.register(SHADER_PARAM_CONSTRUCT, |_, a| a[0].into_ret());
    e.register(0x0e9f_0094, |_, _| 0x200u32.into_ret());
    e.register(0x0e9f_0098, |_, _| 0x8000_0000u32.into_ret());
    let slots: Vec<u32> = (0..0x60u32).map(|i| 0x0e9f_0000 + 4 * i).collect();
    e.put_vtable(0x0e9e_0000, &slots);
    e.register(IMAGE_SPACE_TEXTURE_GET_TEXTURE, |e, _| {
        let object = e.mem.alloc(4);
        e.mem.set_u32(object, 0x0e9e_0000);
        object.into_ret()
    });
    e.set_global::<f32>(TWO_TO_32_01099378, 4_294_967_296.0);
}

fn effect(e: &mut Engine) -> u32 {
    let this = e.mem.alloc(0x58);
    let first = e.mem.alloc(0x14);
    let second = e.mem.alloc(0x14);
    e.mem.set_u32(this + 0x1c, first);
    e.mem.set_u32(this + 0x2c, second);
    this
}

const NI_ALLOCATE_00AA13E0: u32 = 0x00aa_13e0;

const FOG_PROPERTY_CONSTRUCT: u32 = 0x00bb_8180;

const PROPERTY_COPY_00A99E00: u32 = 0x00a9_9e00;

const PROPERTY_VIEWER_STRINGS_00A9A2A0: u32 = 0x00a9_a2a0;

const FOG_RTTI_012007E0: u32 = 0x0120_07e0;

const CONSTANT_011AE5FC: u32 = 0x011a_e5fc;

const PARAMETER_VALUE_012007EC: u32 = 0x0120_07ec;

const PASS_012007FC: u32 = 0x0120_07fc;

const TEXTURE_CALL_00D47A40: u32 = 0x00d4_7a40;

const EFFECT_CALL_00BA3E30: u32 = 0x00ba_3e30;

const OBJECTS_01200DD8: u32 = 0x0120_0dd8;

const OBJECTS_01200C48: u32 = 0x0120_0c48;

const OBJECTS_01200D10: u32 = 0x0120_0d10;

const RENDERER_CALL_00E814B0: u32 = 0x00e8_14b0;

fn n071_effect(e: &mut Engine) -> (u32, Vec<u32>) {
    let this = vobject(e, 0x40, &[]);
    let textures: Vec<u32> = (0..5)
        .map(|i| if i == 2 || i == 4 { 0 } else { 0x7000 + i })
        .collect();
    let array = e.mem.alloc(0x14);
    for (i, t) in textures.iter().enumerate() {
        e.mem.set_u32(array + 4 * i as u32, *t);
    }
    e.mem.set_u32(this + 0x2c, array);
    (this, textures)
}

fn constants_rig(e: &mut Engine) -> (u32, [u32; 2]) {
    rig(e);
    for page in [0x0109_9000u32, 0x011a_e000, 0x0120_0000] {
        e.map(page, 0x1000);
    }
    for target in [
        TEXTURE_SET_00BA37F0,
        SHADER_PARAM_SET_PIXEL_CONSTANT,
        TEXTURE_CALL_00D47A40,
    ] {
        e.register(target, |_, _| Ret::default());
    }
    e.set_global(TEXTURE_01200810, 0x810u32);
    e.set_global(TEXTURE_01200814, 0x814u32);
    e.set_global(SCALE_011AE5E8, 2.0f32);
    e.set_global(TWO_TO_32_01099378, 4_294_967_296.0f32);
    e.set_global(CONSTANT_011AE5EC, 1.0f32);
    e.set_global(CONSTANT_011AE5FC, 9.0f32);
    e.set_global(PARAMETER_VALUE_012007EC, 0x7ec_u32);
    let (this, _) = n071_effect(e);
    let parameters = [e.mem.alloc(0x88), e.mem.alloc(0x88)];
    let array = e.mem.alloc(8);
    e.mem.set_u32(array, parameters[0]);
    e.mem.set_u32(array + 4, parameters[1]);
    e.mem.set_u32(this + 0x1c, array);
    (this, parameters)
}
fn check(diff: Diff) -> Diff {
    diff.control_words(super::ROUNDING_BY_THREAD)
        .family_with_doubles(&SHADER)
        .family_with_doubles(&engine_typed::scene::SCENE)
        .family_with_doubles(&engine_typed::process::PROCESS)
        .family_with_doubles(&engine_typed::crt::CRT)
        .family_with_doubles(&engine_typed::draw::DRAW)
        .family_with_doubles(&engine_typed::nimain::NIMAIN)
}
#[test]
fn construct() {
    Diff::new(entry!(0x00bb_8900, fog_effect::construct(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            engine(e);
            for index in 0..4 {
                e.set_global(WORDS_011A9BE0 + 4 * index, 0x0e00_0010 + index);
            }
            let this = e.mem.alloc(0x58);
            e.mem.write(this, &[0xcc; 8]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn construct_overlay() {
    Diff::new(entry!(0x00bb_9180, fog_effect::construct_overlay(Ptr) -> Ptr))
        .with(check)
        .setup(|e, _| {
            engine(e);
            let this = e.mem.alloc(0x58);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn delete_property() {
    Diff::new(entry!(0x00bb_8250, fog_effect::delete_property(Ptr, u32) -> Ptr))
        .with(check)
        .setup(|e, _| {
            b056_engine(e);
            let this = e.mem.alloc(0x64);
            args![this, 1u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_8250, fog_effect::delete_property(Ptr, u32) -> Ptr))
        .with(check)
        .setup(|e, _| {
            b056_engine(e);
            let this = e.mem.alloc(0x64);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
fn teardown_effect(e: &mut Engine, params: bool, textures: bool) -> u32 {
    b056_engine(e);
    let this = effect(e);
    if params {
        e.register(0x0e74_0000, |_, _| Ret::default());
        e.put_vtable(0x0e75_0000, &[0x0e74_0000]);
        let parameters = e.mem.u32(this + 0x1c);
        for offset in [0, 4] {
            let parameter = e.mem.alloc(8);
            e.mem.set_u32(parameter, 0x0e75_0000);
            e.mem.set_u32(parameters + offset, parameter);
        }
    }
    if textures {
        let slots = e.mem.u32(this + 0x2c);
        for index in 1..5 {
            let texture = e.mem.alloc(0x10);
            e.mem.set_u32(slots + index * 4, texture);
        }
    }
    this
}

#[test]
fn destroy() {
    Diff::new(entry!(0x00bb_83d0, fog_effect::destroy(Ptr)))
        .with(check)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            let this = teardown_effect(e, c.word(0) != 0, c.word(1) != 0);
            let shared = object(e, 1);
            e.set_global::<u32>(TEXTURE_01200814, shared);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn destroy_overlay() {
    Diff::new(entry!(0x00bb_8ea0, fog_effect::destroy_overlay(Ptr)))
        .with(check)
        .inputs(&[Input::Flag, Input::Flag])
        .setup(|e, c| {
            let this = teardown_effect(e, c.word(0) != 0, c.word(1) != 0);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn setup() {
    Diff::new(entry!(0x00bb_89b0, fog_effect::setup(Ptr, Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            b056_engine(e);
            e.set_global::<u32>(TEXTURE_01200810, 0x0e60_0000);
            e.set_global::<u32>(TEXTURE_01200814, 0x0e61_0000);
            let shared = object(e, 1);
            e.set_global::<u32>(TEXTURE_01200818, shared);
            e.set_global::<f32>(SCALE_011AE5E8, 2.0);
            e.set_global::<u8>(FLAG_012007F8, 1);
            e.set_global::<f32>(CONSTANT_011AE5EC, 5.0);
            let this = effect(e);
            let textures = e.mem.u32(this + 0x2c);
            e.mem.set_u32(textures, 0x0e70_0000);
            e.mem.set_u8(this + 4, 9);
            let owner = e.mem.alloc(0xc);
            let held = e.mem.alloc(0x128);
            e.mem.set_u32(owner + 8, held);
            e.mem.set_u32(held + 0x120, 0x0e71_0120);
            e.mem.set_u32(held + 0x124, 0x0e71_0124);
            args![this, owner, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_89b0, fog_effect::setup(Ptr, Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            b056_engine(e);
            let this = effect(e);
            let owner = e.mem.alloc(0xc);
            let held = e.mem.alloc(0x128);
            e.mem.set_u32(owner + 8, held);
            args![this, owner, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn release_overlay() {
    Diff::new(entry!(0x00bb_9010, fog_effect::release_overlay(Ptr)))
        .with(check)
        .setup(|e, _| {
            b056_engine(e);
            let this = effect(e);
            let textures = e.mem.u32(this + 0x2c);
            e.mem.set_u32(textures + 4, 0x0e56_0001);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn update_overlay() {
    Diff::new(entry!(0x00bb_9020, fog_effect::update_overlay(Ptr, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            b056_engine(e);
            e.register(SHADER_PARAM_SET_PIXEL_CONSTANT, |_, _| {
                0x1234_5601u32.into_ret()
            });
            e.set_global::<f32>(CONSTANT_011AE600, 3.0);
            e.set_global::<f32>(CONSTANT_01200834, 4.0);
            let this = effect(e);
            let parameters = e.mem.u32(this + 0x1c);
            e.mem.set_u32(parameters, 0x0e80_0000);
            let textures = e.mem.u32(this + 0x2c);
            e.mem.set_u32(textures + 4, 0x0e56_0001);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_9020, fog_effect::update_overlay(Ptr, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            b056_engine(e);
            e.register(SHADER_PARAM_SET_PIXEL_CONSTANT, |_, _| {
                0x1234_5601u32.into_ret()
            });
            e.set_global::<f32>(CONSTANT_011AE600, 3.0);
            e.set_global::<f32>(CONSTANT_01200834, 4.0);
            let this = effect(e);
            let parameters = e.mem.u32(this + 0x1c);
            e.mem.set_u32(parameters, 0x0e80_0000);
            let textures = e.mem.u32(this + 0x2c);
            let _p = 0x0e80_0000;
            e.mem.set_u32(textures + 4, 0);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn setup_overlay() {
    Diff::new(entry!(
        0x00bb_9200,
        fog_effect::setup_overlay(Ptr, Ptr, u32)
    ))
    .with(check)
    .setup(|e, _| {
        b056_engine(e);
        e.set_global::<u32>(TEXTURE_0120083C, 0x0e60_0000);
        e.set_global::<u32>(TEXTURE_01200840, 0x0e61_0000);
        let this = effect(e);
        let textures = e.mem.u32(this + 0x2c);
        e.mem.set_u32(textures, 0x0e70_0000);
        let owner = e.mem.alloc(0xc);
        let held = e.mem.alloc(0x138);
        e.mem.set_u32(owner + 8, held);
        e.mem.set_u32(held + 0x134, 0x0e71_0134);
        args![this, owner, 0u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn allocate_passes() {
    Diff::new(entry!(0x00bb_9560, fog_effect::allocate_passes(Ptr) -> bool))
        .with(check)
        .setup(|e, _| {
            b056_engine(e);
            let this = e.mem.alloc(4);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn set_stage() {
    Diff::new(entry!(0x00bb_9640, fog_effect::set_stage(Ptr, u32, Ptr)))
        .with(check)
        .setup(|e, _| {
            b056_engine(e);
            e.register(0x0e9f_00e0, |_, _| 0x55u32.into_ret());
            let object = e.mem.alloc(4);
            e.mem.set_u32(object, 0x0e9e_0000);
            args![0u32, 0x0e33_0000u32, object].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn clone_property() {
    Diff::new(entry!(0x00bb_8280, fog_effect::clone_property(Ptr, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.register(NI_ALLOCATE_00AA13E0, |e, a| e.mem.alloc(a[0]).into_ret());
            e.register(FOG_PROPERTY_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(PROPERTY_COPY_00A99E00, |_, _| Ret::default());
            args![0x500u32, 7u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_8280, fog_effect::clone_property(Ptr, u32) -> u32))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.register(FOG_PROPERTY_CONSTRUCT, |_, a| a[0].into_ret());
            e.register(PROPERTY_COPY_00A99E00, |_, _| Ret::default());
            e.register(NI_ALLOCATE_00AA13E0, |_, _| 0u32.into_ret());
            args![0x500u32, 7u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn viewer_strings() {
    Diff::new(entry!(0x00bb_8300, fog_effect::viewer_strings(Ptr, u32)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.map(0x0120_0000, 0x1000);
            e.set_global(FOG_RTTI_012007E0, 0x7e0u32);
            e.register(PROPERTY_VIEWER_STRINGS_00A9A2A0, |_, _| Ret::default());
            e.register(VIEWER_STRING, |_, _| 0x51u32.into_ret());
            e.register(VIEWER_STRING_FLOAT, |_, a| a[0].into_ret());
            e.register(STRINGS_SET_SIZE, |_, _| Ret::default());
            e.register(STRINGS_SET_AT, |e, a| {
                let size = e.mem.u16(a[0] + 0xa);
                e.mem.set_u16(a[0] + 0xa, size + 1);
                let word = e.mem.u32(a[2]);
                e.mem.set_u32(a[0] + 0x20 + 4 * a[1], word);
                Ret::default()
            });
            let strings = e.mem.alloc(0x40);
            e.mem.set_u16(strings + 8, 8);
            let this = e.mem.alloc(0x40);
            e.mem.set_u32(this + 0x2c, 0x7f80_0001);
            e.mem.set_f32(this + 0x30, 2.5);
            args![this, strings].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn release_textures() {
    Diff::new(entry!(0x00bb_8590, fog_effect::release_textures(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.map(0x0120_0000, 0x1000);
            e.register(TEXTURE_SET_00BA37F0, |_, _| Ret::default());
            let shared = object(e, 1);
            e.set_global(TEXTURE_01200818, shared);
            let (this, _textures) = n071_effect(e);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn supply() {
    Diff::new(entry!(0x00bb_85e0, fog_effect::supply(Ptr, u32) -> bool))
        .with(check)
        .setup(|e, _| {
            let (this, _parameters) = constants_rig(e);
            e.register(IMAGE_SPACE_TEXTURE_GET_TEXTURE, |_, _| 0x1780u32.into_ret());
            e.mem.set_u16(this + 0x32, 2);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_85e0, fog_effect::supply(Ptr, u32) -> bool))
        .with(check)
        .setup(|e, _| {
            let (this, _parameters) = constants_rig(e);
            let shared = e.mem.alloc(8);
            e.set_global(TEXTURE_01200818, shared);
            e.set_global(PASS_012007FC, 1u32);
            e.set_global(FLAG_012007F8, 1u8);
            let sized = vobject(e, 8, &[(0x94, 4), (0x98, 0xffff_fffc)]);
            e.register_double(IMAGE_SPACE_TEXTURE_GET_TEXTURE, move |_, _| {
                sized.into_ret()
            });
            let array = e.mem.u32(this + 0x2c);
            e.mem.set_u32(array + 8, 0x7002);
            args![this, 0u32].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn render() {
    Diff::new(entry!(
        0x00bb_8890,
        fog_effect::render(Ptr, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        e.map(0x0120_0000, 0x1000);
        e.register(EFFECT_CALL_00BA3E30, |_, _| Ret::default());
        let this = vobject(e, 0x40, &[]);
        let parameters = e.mem.alloc(8);
        e.mem.set_u32(parameters, 0xa0);
        e.mem.set_u32(parameters + 4, 0xa1);
        e.mem.set_u32(this + 0x1c, parameters);
        let first = vobject(e, 8, &[]);
        let second = vobject(e, 8, &[]);
        let objects = e.mem.alloc(8);
        e.mem.set_u32(objects, first);
        e.mem.set_u32(objects + 4, second);
        e.mem.set_u32(this + 0xc, objects);
        args![this, 1u32, 2u32, 3u32, 4u32].to_vec()
    })
    .run()
    .assert_same();
    Diff::new(entry!(
        0x00bb_8890,
        fog_effect::render(Ptr, u32, u32, u32, u32)
    ))
    .with(check)
    .setup(|e, _| {
        rig(e);
        e.map(0x0120_0000, 0x1000);
        e.register(EFFECT_CALL_00BA3E30, |_, _| Ret::default());
        let this = vobject(e, 0x40, &[]);
        let parameters = e.mem.alloc(8);
        e.mem.set_u32(parameters, 0xa0);
        e.mem.set_u32(parameters + 4, 0xa1);
        e.mem.set_u32(this + 0x1c, parameters);
        let first = vobject(e, 8, &[]);
        let second = vobject(e, 8, &[]);
        let objects = e.mem.alloc(8);
        e.mem.set_u32(objects, first);
        e.mem.set_u32(objects + 4, second);
        e.mem.set_u32(this + 0xc, objects);
        e.set_global(PASS_012007FC, 1u32);
        args![this, 1u32, 2u32, 3u32, 4u32].to_vec()
    })
    .run()
    .assert_same();
}
#[test]
fn initialize() {
    Diff::new(entry!(0x00bb_9590, fog_effect::initialize(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.map(0x0120_1000, 0x1000);
            e.register(CALL_00C072C0, |_, _| Ret::default());
            let this = vobject(e, 8, &[]);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
#[test]
fn reset() {
    Diff::new(entry!(0x00bb_9660, fog_effect::reset(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.map(0x0120_0000, 0x1000);
            e.register(RENDERER_CALL_00E814B0, |_, _| Ret::default());
            let this = e.mem.alloc(0x30);
            let a = vobject(e, 8, &[]);
            let b = vobject(e, 8, &[]);
            let c = vobject(e, 8, &[]);
            e.set_global(OBJECTS_01200DD8 + 0xe0, a);
            e.set_global(OBJECTS_01200C48 + 0xc4, b);
            e.set_global(OBJECTS_01200D10, c);
            args![this].to_vec()
        })
        .run()
        .assert_same();
    Diff::new(entry!(0x00bb_9660, fog_effect::reset(Ptr)))
        .with(check)
        .setup(|e, _| {
            rig(e);
            e.map(0x0120_0000, 0x1000);
            e.register(RENDERER_CALL_00E814B0, |_, _| Ret::default());
            let this = e.mem.alloc(0x30);
            let a = vobject(e, 8, &[]);
            let b = vobject(e, 8, &[]);
            let c = vobject(e, 8, &[]);
            e.set_global(OBJECTS_01200DD8 + 0xe0, a);
            e.set_global(OBJECTS_01200C48 + 0xc4, b);
            e.set_global(OBJECTS_01200D10, c);
            e.mem.set_u32(this + 0x28, 1);
            args![this].to_vec()
        })
        .run()
        .assert_same();
}
